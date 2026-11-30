use std::{fs, io, path::PathBuf};

use optiscaler_desktop::library::{ErrorCode, LibraryError, LibrarySource};
use serde_json::{Value, json};
use tempfile::TempDir;

const HISTORICAL: &[u8] = include_bytes!("fixtures/games.json");
const SNAPSHOT: &str = include_str!("fixtures/snapshot.json");
const ERRORS: &str = include_str!("fixtures/errors.json");

fn copy_of(bytes: &[u8]) -> (TempDir, PathBuf, LibrarySource) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("games.json");
    fs::write(&path, bytes).unwrap();
    let source = LibrarySource::new(Some(path.clone()));
    (directory, path, source)
}

#[test]
fn legacy_snapshot_matches_shared_dto_and_preserves_source_on_reopen() {
    let (directory, path, source) = copy_of(HISTORICAL);
    let expected: Value = serde_json::from_str(SNAPSHOT).unwrap();
    let actual = serde_json::to_value(source.load().unwrap()).unwrap();
    assert_eq!(actual, expected);
    let reopened = LibrarySource::new(Some(path.clone())).load().unwrap();
    assert_eq!(serde_json::to_value(reopened).unwrap(), expected);
    assert_eq!(fs::read(path).unwrap(), HISTORICAL);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn defaults_and_platform_table_match_the_legacy_model() {
    let records: Vec<_> = (0..=10)
        .map(|value| json!({ "Name": format!("Game {value}"), "AppId": value.to_string(), "Platform": value }))
        .chain([json!({ "AppId": "default", "Name": "Old sparse game" })])
        .collect();
    let (_dir, _path, source) = copy_of(&serde_json::to_vec(&records).unwrap());
    let snapshot = serde_json::to_value(source.load().unwrap()).unwrap();
    let platforms: Vec<_> = snapshot["games"]
        .as_array()
        .unwrap()
        .iter()
        .map(|game| game["platform"].as_str().unwrap())
        .collect();
    assert_eq!(
        platforms,
        [
            "steam",
            "epic",
            "gog",
            "xbox",
            "ea",
            "battleNet",
            "ubisoft",
            "lutris",
            "manual",
            "custom",
            "unknown",
            "steam"
        ]
    );
    assert_eq!(
        snapshot["warnings"],
        json!([{ "code": "unknownPlatform", "recordIndex": 10 }])
    );
    assert_eq!(snapshot["games"][11]["displayOrder"], 0);
    assert_eq!(snapshot["games"][11]["isFavorite"], false);
    assert_eq!(snapshot["games"][11]["installPath"], "");
}

#[test]
fn accepts_empty_library_and_bom_with_byte_revision() {
    let (_dir, path, source) = copy_of(b"[]");
    let empty = source.load().unwrap();
    assert!(empty.games.is_empty() && empty.warnings.is_empty());
    fs::write(path, b"\xef\xbb\xbf[]").unwrap();
    let bom = source.load().unwrap();
    assert!(bom.games.is_empty() && bom.warnings.is_empty());
    assert_ne!(empty.revision, bom.revision);
}

#[test]
fn malformed_json_and_incompatible_records_are_distinct() {
    for bytes in [
        b"".as_slice(),
        b"  ",
        b"[",
        b"[17,",
        b"[] garbage",
        b"[\"\xff\"]",
    ] {
        let (_dir, _, source) = copy_of(bytes);
        assert_eq!(source.load().unwrap_err().code, ErrorCode::InvalidJson);
    }
    for bytes in [
        b"null".as_slice(),
        b"{}",
        b"[null]",
        br#"[{"AppId":"fixture"}]"#,
        br#"[["fixture","Fixture"]]"#,
        br#"[{"AppId":"fixture","Name":"Fixture","FrameGenerationSettings":[]}]"#,
        br#"[{"AppId":"fixture","Name":"Fixture","UpscalingQualitySettings":[]}]"#,
        br#"[{"AppId":"fixture","Name":"Fixture","OutputUpscalerSettings":[]}]"#,
        br#"[{"AppId":"fixture","Name":"Fixture","Platform":"Steam"}]"#,
        br#"[{"AppId":"fixture","Name":"Fixture","Name":"Duplicate name"}]"#,
    ] {
        let (_dir, _, source) = copy_of(bytes);
        assert_eq!(source.load().unwrap_err().code, ErrorCode::InvalidRecord);
    }
}

#[test]
fn retains_historical_records_without_ids() {
    let (_dir, _, source) = copy_of(
        br#"[
        {"AppId":"","Name":"Heroic game","Platform":9},
        {"Name":"Sparse game","Platform":9},
        {"AppId":"   ","Name":"Fixture","Platform":99}
    ]"#,
    );
    let snapshot = serde_json::to_value(source.load().unwrap()).unwrap();
    assert_eq!(snapshot["games"][0]["id"], "");
    assert_eq!(snapshot["games"][1]["id"], "");
    assert_eq!(snapshot["games"][2]["id"], "   ");
    assert_eq!(
        snapshot["warnings"],
        json!([
            { "code": "missingId", "recordIndex": 0 },
            { "code": "missingId", "recordIndex": 1 },
            { "code": "unknownPlatform", "recordIndex": 2 },
            { "code": "missingId", "recordIndex": 2 }
        ])
    );
}

#[test]
fn detects_duplicates_only_within_the_same_platform_namespace() {
    let (_dir, _, source) = copy_of(
        br#"[
        {"AppId":"same","Name":"Steam record","Platform":0},
        {"AppId":"same","Name":"Epic record","Platform":1},
        {"AppId":"same","Name":"Unrecognized platform","Platform":99},
        {"AppId":"same","Name":"Another unrecognized platform","Platform":100},
        {"AppId":"same","Name":"Repeated ID in platform 100","Platform":100},
        {"AppId":"Manual_fixture","Name":"Old Manual record","Platform":7},
        {"AppId":"Manual_fixture","Name":"Repeated Manual ID","Platform":8}
    ]"#,
    );
    let snapshot = serde_json::to_value(source.load().unwrap()).unwrap();
    assert_eq!(snapshot["games"].as_array().unwrap().len(), 7);
    assert_eq!(
        snapshot["warnings"],
        json!([
            { "code": "unknownPlatform", "recordIndex": 2 },
            { "code": "unknownPlatform", "recordIndex": 3 },
            { "code": "unknownPlatform", "recordIndex": 4 },
            { "code": "duplicateId", "recordIndex": 4 },
            { "code": "duplicateId", "recordIndex": 6 }
        ])
    );
}

#[test]
fn selected_source_and_filesystem_errors_are_distinct() {
    let (_dir, path, source) = copy_of(b"[]");
    assert_eq!(
        LibrarySource::new(None).load().unwrap_err().code,
        ErrorCode::SourceRequired
    );
    for invalid in [
        PathBuf::from("games.json"),
        path.with_file_name("config.json"),
    ] {
        assert_eq!(
            LibrarySource::new(Some(invalid)).load().unwrap_err().code,
            ErrorCode::InvalidSource
        );
    }
    fs::remove_file(&path).unwrap();
    assert_eq!(source.load().unwrap_err().code, ErrorCode::NotFound);
    fs::create_dir(&path).unwrap();
    assert_eq!(source.load().unwrap_err().code, ErrorCode::InvalidSource);

    let denied = LibraryError::from(io::Error::new(
        io::ErrorKind::PermissionDenied,
        "fixture-private",
    ));
    let unknown = LibraryError::from(io::Error::other("fixture-private"));
    assert_eq!(denied.code, ErrorCode::AccessDenied);
    assert_eq!(unknown.code, ErrorCode::Unavailable);
}

#[cfg(unix)]
#[test]
fn rejects_symlink_and_fifo() {
    use std::{os::unix::fs::symlink, process::Command};
    let (_dir, path, source) = copy_of(b"[]");
    let other = path.with_file_name("other.json");
    fs::rename(&path, &other).unwrap();
    symlink(&other, &path).unwrap();
    assert_eq!(source.load().unwrap_err().code, ErrorCode::InvalidSource);
    fs::remove_file(&path).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(source.load().unwrap_err().code, ErrorCode::InvalidSource);
    assert_eq!(fs::read(other).unwrap(), b"[]");
}

#[test]
fn limits_bytes_read_including_trailing_data() {
    const LIMIT: usize = 16 * 1024 * 1024;
    let mut bytes = vec![b' '; LIMIT];
    bytes[..2].copy_from_slice(b"[]");
    let (_dir, path, source) = copy_of(&bytes);
    assert!(source.load().unwrap().games.is_empty());
    bytes.push(b' ');
    fs::write(path, bytes).unwrap();
    assert_eq!(source.load().unwrap_err().code, ErrorCode::TooLarge);
}

#[test]
fn limits_record_count_before_projecting_games() {
    let records = |count| {
        serde_json::to_vec(&vec![json!({ "AppId": "fixture", "Name": "Game" }); count]).unwrap()
    };
    let (_dir, path, source) = copy_of(&records(10_000));
    assert_eq!(source.load().unwrap().games.len(), 10_000);
    fs::write(path, records(10_001)).unwrap();
    assert_eq!(source.load().unwrap_err().code, ErrorCode::TooLarge);
}

#[test]
fn error_envelopes_match_shared_examples_without_os_detail() {
    use ErrorCode::*;
    let actual: Vec<_> = [
        SourceRequired,
        InvalidSource,
        NotFound,
        AccessDenied,
        InvalidJson,
        InvalidRecord,
        TooLarge,
        Unavailable,
    ]
    .into_iter()
    .map(LibraryError::from)
    .collect();
    assert_eq!(
        serde_json::to_value(actual).unwrap(),
        serde_json::from_str::<Value>(ERRORS).unwrap()
    );
}
