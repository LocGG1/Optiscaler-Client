use std::fs;

use std::process::Command;

use optiscaler_desktop::profile::{LibraryChange, NativeSnapshot, ProfileError, ProfileStore};
use tempfile::TempDir;

struct Fixture {
    _temporary: TempDir,
    native: std::path::PathBuf,
    source: std::path::PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("legacy");
        let native = temporary.path().join("native");
        fs::create_dir(&source).unwrap();
        fs::write(
            source.join("games.json"),
            include_bytes!("fixtures/games.json"),
        )
        .unwrap();
        Self {
            _temporary: temporary,
            native,
            source,
        }
    }

    fn open(&self) -> ProfileStore {
        ProfileStore::new(self.native.clone(), self.source.clone())
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[test]
#[ignore = "requires an isolated operating-system credential store"]
fn native_vault_import() {
    const KEY: &str = "m2-vault-fixture-grid";
    const USER: &str = "m2-vault-fixture-user";
    const PASSWORD: &str = "m2-vault-fixture-password";
    let expected = std::env::var("OPTISCALER_TEST_VAULT_STATE").unwrap();
    assert!(matches!(expected.as_str(), "available" | "pending"));

    let fixture = Fixture::new();
    let config = serde_json::json!({
        "SteamGridDBApiKey": KEY,
        "Network": { "ProxyUsername": USER, "ProxyPassword": PASSWORD }
    });
    let source_config = fixture.source.join("config.json");
    let config = serde_json::to_vec(&config).unwrap();
    fs::write(&source_config, &config).unwrap();
    let snapshot = fixture.open().import(None).unwrap();
    let read_native = |name| {
        serde_json::from_slice::<serde_json::Value>(&fs::read(fixture.native.join(name)).unwrap())
            .expect("invalid native credential document")
    };
    let published = read_native("credentials.json");
    let intent = read_native("credential-intent.json");

    let proxy = serde_json::to_vec(&(Some(USER), Some(PASSWORD))).unwrap();
    let mut mismatched = Vec::new();
    let mut cleanup_succeeded = true;
    for (purpose, secret) in [
        ("steamGridDb", KEY.as_bytes()),
        ("proxyAuthentication", &proxy),
    ] {
        let entry = &published["entries"][purpose];
        if expected == "available" {
            let reference = intent["references"][purpose].as_str().unwrap();
            let credential =
                keyring::Entry::new("io.optiscaler.client.preview", reference).unwrap();
            let matches = entry["state"] == "available"
                && entry["reference"] == reference
                && credential.get_secret().is_ok_and(|value| value == secret);
            if !matches {
                mismatched.push((purpose, entry["reason"] == "vaultUnavailable"));
            }
            cleanup_succeeded &= matches!(
                credential.delete_credential(),
                Ok(()) | Err(keyring::Error::NoEntry)
            );
        } else {
            assert!(
                entry["state"] == "pending"
                    && entry["reason"] == "vaultUnavailable"
                    && entry.get("reference").is_none(),
                "unexpected pending entry for {purpose}"
            );
        }
    }
    assert!(
        mismatched.is_empty(),
        "credential readback mismatch (purpose, vault unavailable): {mismatched:?}"
    );
    assert!(cleanup_succeeded, "fixture credential cleanup failed");
    assert_eq!(
        snapshot.import_summary.pending_credentials,
        if expected == "available" { 0 } else { 2 }
    );
    assert!(snapshot.import_summary.legacy_plaintext);
    assert_eq!(snapshot.games.len(), 6);
    assert_eq!(
        fixture.open().snapshot().unwrap().unwrap().revision,
        snapshot.revision
    );
    assert!(fs::read(&source_config).unwrap() == config);

    for file in fs::read_dir(&fixture.native).unwrap() {
        let file = file.unwrap();
        if file.file_type().unwrap().is_file() {
            let bytes = fs::read(file.path()).unwrap();
            for input in [KEY, USER, PASSWORD] {
                assert!(
                    !bytes
                        .windows(input.len())
                        .any(|window| window == input.as_bytes()),
                    "fixture credential found in native profile"
                );
            }
        }
    }
}

#[test]
fn import_keeps_historical_bytes_and_native_keys_across_reopening() {
    let fixture = Fixture::new();
    let source_file = fixture.source.join("games.json");
    let historical = fs::read(&source_file).unwrap();
    let store = fixture.open();
    assert!(store.snapshot().unwrap().is_none());
    let first = store.import(None).unwrap();
    assert_eq!(first.games.len(), 6);
    assert_eq!(first.import_summary.games, 6);
    assert_ne!(first.games[0].key, first.games[5].key);
    assert_eq!(first.games[0].game.id, first.games[5].game.id);
    assert_eq!(
        serde_json::to_value(&first.games[1].game).unwrap()["frameGenerationSettings"]["dynamicTargetFps"],
        72.0
    );
    assert_eq!(fs::read(&source_file).unwrap(), historical);
    assert_eq!(fs::read_dir(&fixture.source).unwrap().count(), 1);
    assert_eq!(
        store.import(None).unwrap_err(),
        ProfileError::AlreadyImported
    );
    let second = fixture.open();
    assert_eq!(second.snapshot().unwrap_err(), ProfileError::ProfileBusy);
    let child = || {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "separate_process_observes_writer_lock"])
            .env("OPTISCALER_TEST_NATIVE_ROOT", &fixture.native)
            .env("OPTISCALER_TEST_LEGACY_ROOT", &fixture.source);
        command
    };
    let held = child()
        .env("OPTISCALER_TEST_EXPECT_BUSY", "1")
        .output()
        .unwrap();
    assert!(
        held.status.success(),
        "{}",
        String::from_utf8_lossy(&held.stdout)
    );
    drop(store);
    let released = child().output().unwrap();
    assert!(
        released.status.success(),
        "{}",
        String::from_utf8_lossy(&released.stdout)
    );
    let reopened = second.snapshot().unwrap().unwrap();
    assert_eq!(
        serde_json::to_value(reopened).unwrap(),
        serde_json::to_value(first).unwrap()
    );
    assert_eq!(fs::read(source_file).unwrap(), historical);
}

#[test]
fn separate_process_observes_writer_lock() {
    let Some(native) = std::env::var_os("OPTISCALER_TEST_NATIVE_ROOT") else {
        return;
    };
    let legacy = std::env::var_os("OPTISCALER_TEST_LEGACY_ROOT").unwrap();
    let snapshot = ProfileStore::new(native.into(), legacy.into()).snapshot();
    if std::env::var_os("OPTISCALER_TEST_EXPECT_BUSY").is_some() {
        assert_eq!(snapshot.unwrap_err(), ProfileError::ProfileBusy);
    } else {
        assert_eq!(snapshot.unwrap().unwrap().games.len(), 6);
    }
}

#[test]
fn edits_preserve_collection_and_reject_stale_revision() {
    let fixture = Fixture::new();
    let store = fixture.open();
    let initial = store.import(None).unwrap();
    let first = initial.games[1].key;
    let second = initial.games[5].key;
    let edited = store
        .change(
            &initial.revision,
            LibraryChange::Favorite {
                key: first,
                value: false,
            },
            None,
        )
        .unwrap();
    assert_eq!(edited.games.len(), initial.games.len());
    assert!(initial.games[1].game.is_favorite);
    assert!(!edited.games[1].game.is_favorite);
    let library = fixture.native.join("library.json");
    let bytes_after_edit = fs::read(&library).unwrap();
    assert_eq!(
        store
            .change(
                &initial.revision,
                LibraryChange::Remove { key: second },
                None
            )
            .unwrap_err(),
        ProfileError::Conflict {
            revision: edited.revision.clone()
        }
    );
    assert_eq!(fs::read(&library).unwrap(), bytes_after_edit);
    let ordered = store
        .change(
            &edited.revision,
            LibraryChange::Reorder {
                keys: vec![second, first],
            },
            None,
        )
        .unwrap();
    let order = |profile: &NativeSnapshot, key| {
        profile
            .games
            .iter()
            .find(|game| game.key == key)
            .unwrap()
            .game
            .display_order
    };
    let unselected = ordered.games[0].key;
    assert!(order(&ordered, second) < order(&ordered, unselected));
    assert!(order(&ordered, unselected) < order(&ordered, first));

    let game_folder = fixture._temporary.path().join("manual");
    fs::create_dir(&game_folder).unwrap();
    fs::write(game_folder.join("private-test.txt"), b"preserve").unwrap();
    let executable = game_folder.join("New game.exe");
    fs::write(&executable, b"inert fixture").unwrap();
    let added = store
        .change(
            &ordered.revision,
            LibraryChange::Add {
                name: String::new(),
            },
            Some(executable.clone()),
        )
        .unwrap();
    assert_eq!(added.games.len(), ordered.games.len() + 1);
    assert_eq!(added.games.last().unwrap().game.name, "New game");
    assert_eq!(
        std::path::Path::new(&added.games.last().unwrap().game.executable_path),
        fs::canonicalize(&executable).unwrap()
    );
    let key = added.games.last().unwrap().key;
    let removed = store
        .change(&added.revision, LibraryChange::Remove { key }, None)
        .unwrap();
    assert_eq!(removed.games.len(), initial.games.len());
    assert_eq!(
        fs::read(game_folder.join("private-test.txt")).unwrap(),
        b"preserve"
    );
    assert_eq!(fs::read(&executable).unwrap(), b"inert fixture");
    assert_eq!(fs::read_dir(&game_folder).unwrap().count(), 2);
    drop(store);
    assert_eq!(
        fixture.open().snapshot().unwrap().unwrap().revision,
        removed.revision
    );
}

#[test]
fn rejects_truncated_source_and_later_schema_without_writing_over_them() {
    let fixture = Fixture::new();
    let store = fixture.open();
    let historical = fixture.source.join("games.json");
    fs::write(&historical, b"[{").unwrap();
    assert_eq!(store.import(None).unwrap_err(), ProfileError::InvalidJson);
    assert_eq!(fs::read(&historical).unwrap(), b"[{");
    assert!(!fixture.native.exists());

    fs::write(&historical, b"[]").unwrap();
    let imported = store.import(None).unwrap();
    let library = fixture.native.join("library.json");
    let future = br#"{"schemaVersion":2,"otherField":null}"#;
    fs::write(&library, future).unwrap();
    assert_eq!(store.snapshot().unwrap_err(), ProfileError::FutureVersion);
    assert_eq!(
        store
            .change(
                &imported.revision,
                LibraryChange::Remove {
                    key: uuid::Uuid::new_v4()
                },
                None
            )
            .unwrap_err(),
        ProfileError::FutureVersion
    );
    assert_eq!(fs::read(library).unwrap(), future);
}

#[test]
fn rejects_overlapping_roots_and_allows_a_confirmed_missing_default() {
    let fixture = Fixture::new();
    let nested = fixture.source.join("native");
    let nested_store = ProfileStore::new(nested.clone(), fixture.source.clone());
    assert_eq!(
        nested_store.import(None).unwrap_err(),
        ProfileError::InvalidSource
    );
    assert!(!nested.exists());

    let absent = fixture._temporary.path().join("missing-legacy");
    let empty_store = ProfileStore::new(fixture.native.clone(), absent.clone());
    assert_eq!(
        empty_store.import(Some(&absent)).unwrap_err(),
        ProfileError::NotFound
    );
    assert!(empty_store.import(None).unwrap().games.is_empty());
    assert!(!absent.exists());
}

#[test]
fn blocked_publication_is_retriable_without_replacing_the_source() {
    let fixture = Fixture::new();
    // A complete, independently owned destination appearing before import must win.
    let occupied = fixture.native.join("untouched");
    fs::create_dir(&fixture.native).unwrap();
    fs::write(&occupied, b"occupied").unwrap();
    assert_eq!(
        fixture.open().import(None).unwrap_err(),
        ProfileError::AlreadyImported
    );
    assert_eq!(fs::read(&occupied).unwrap(), b"occupied");
    assert_eq!(fs::read_dir(&fixture.source).unwrap().count(), 1);
    fs::remove_file(occupied).unwrap();
    fs::remove_dir(&fixture.native).unwrap();
    assert_eq!(fixture.open().import(None).unwrap().games.len(), 6);
}

#[test]
fn retry_rebuilds_interrupted_payload_after_source_disappears() {
    let fixture = Fixture::new();
    let attempt = fixture._temporary.path().join(".native.import");
    let payload = attempt.join("payload");
    let source = fs::canonicalize(&fixture.source).unwrap();
    let id = uuid::Uuid::new_v4();
    fs::create_dir_all(&payload).unwrap();
    fs::write(
        attempt.join("profile.json"),
        serde_json::to_vec(&serde_json::json!({
            "schemaVersion": 1, "id": id, "source": source.as_os_str(), "importSummary": null,
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(payload.join("asset-abandoned.ini"), b"[Old]\nValue=1\n").unwrap();
    fs::write(payload.join("profiles.json"), b"{\"obsolete\":true}").unwrap();
    fs::remove_file(fixture.source.join("games.json")).unwrap();
    fs::remove_dir(&fixture.source).unwrap();

    let imported = fixture.open().import(None).unwrap();
    assert!(imported.games.is_empty());
    assert_eq!(imported.import_summary.profiles, 0);
    assert!(!fixture.native.join("asset-abandoned.ini").exists());
    let profile: serde_json::Value =
        serde_json::from_slice(&fs::read(fixture.native.join("profile.json")).unwrap()).unwrap();
    assert_eq!(profile["id"], id.to_string());
    assert!(!attempt.exists());
}

#[test]
fn a_bad_source_can_be_replaced_before_vault_preparation() {
    let fixture = Fixture::new();
    let store = fixture.open();
    let config = fixture.source.join("config.json");
    fs::write(&config, b"{\"Language\":").unwrap();
    assert_eq!(store.import(None).unwrap_err(), ProfileError::InvalidJson);
    assert!(!fixture.native.exists());

    let replacement = fixture._temporary.path().join("stable-copy");
    fs::create_dir(&replacement).unwrap();
    fs::write(replacement.join("games.json"), b"[]").unwrap();
    let imported = store.import(Some(&replacement)).unwrap();
    assert!(imported.games.is_empty());
    assert_eq!(fs::read(config).unwrap(), b"{\"Language\":");
}

#[cfg(unix)]
#[test]
fn aliases_and_nonregular_historical_files_are_rejected() {
    let fixture = Fixture::new();
    let alias = fixture._temporary.path().join("alias");
    std::os::unix::fs::symlink(&fixture.source, &alias).unwrap();
    let nested = alias.join("nested");
    assert_eq!(
        ProfileStore::new(nested.clone(), fixture.source.clone())
            .import(None)
            .unwrap_err(),
        ProfileError::InvalidSource,
    );
    assert!(!nested.exists());

    let historical = fixture.source.join("games.json");
    fs::remove_file(&historical).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&historical)
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(
        fixture.open().import(None).unwrap_err(),
        ProfileError::InvalidSource
    );
    assert!(!fixture.native.exists());
}
