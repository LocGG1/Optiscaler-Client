use std::{collections::BTreeMap, io::Read, path::Path};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{historical::open_regular, library::ErrorCode};

use super::{ProfileError, write_json};

const SERVICE: &str = "io.optiscaler.client.preview";
const INTENT_FILE: &str = "credential-intent.json";
const INTENT_LIMIT: u64 = 4096;

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Purpose {
    SteamGridDb,
    ProxyAuthentication,
}

impl Purpose {
    fn reference(self, profile_id: &str) -> String {
        let label = match self {
            Self::SteamGridDb => "steam-grid-db",
            Self::ProxyAuthentication => "proxy-authentication",
        };
        let mut hash = Sha256::new();
        hash.update(SERVICE);
        hash.update([0]);
        hash.update(profile_id);
        hash.update([0]);
        hash.update(label);
        hash.update([0, 1]);
        hash.finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

pub(super) enum Desired<'a> {
    SteamGridDb(&'a str),
    Proxy {
        username: Option<&'a str>,
        password: Option<&'a str>,
    },
    Reconfigure(Purpose),
}

impl Desired<'_> {
    fn purpose(&self) -> Purpose {
        match self {
            Self::SteamGridDb(_) => Purpose::SteamGridDb,
            Self::Proxy { .. } => Purpose::ProxyAuthentication,
            Self::Reconfigure(purpose) => *purpose,
        }
    }

    fn secret(&self) -> Option<Vec<u8>> {
        match self {
            Self::SteamGridDb(key) => Some(key.as_bytes().to_vec()),
            // Store both fields in one protected entry. JSON here is an in-memory
            // payload sent solely to the OS credential store.
            Self::Proxy { username, password } => serde_json::to_vec(&(username, password)).ok(),
            Self::Reconfigure(_) => None,
        }
    }
}

#[derive(Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Intent {
    schema_version: u32,
    references: BTreeMap<Purpose, String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
enum Credential {
    Available { reference: String },
    Pending { reason: PendingReason },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum PendingReason {
    VaultUnavailable,
    CredentialConflict,
    SourceCredentialMissing,
    RequiresConfiguration,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Credentials {
    schema_version: u32,
    legacy_plaintext: bool,
    entries: BTreeMap<Purpose, Credential>,
}

pub(super) trait Store {
    fn read(&self, reference: &str) -> Result<Option<Vec<u8>>, ()>;
    fn write(&self, reference: &str, secret: &[u8]) -> Result<(), ()>;
}

pub(super) struct SystemStore;

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl Store for SystemStore {
    fn read(&self, reference: &str) -> Result<Option<Vec<u8>>, ()> {
        let entry = keyring::Entry::new(SERVICE, reference).map_err(|_| ())?;
        match entry.get_secret() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(()),
        }
    }

    fn write(&self, reference: &str, secret: &[u8]) -> Result<(), ()> {
        let entry = keyring::Entry::new(SERVICE, reference).map_err(|_| ())?;
        entry.set_secret(secret).map_err(|_| ())
    }
}

#[cfg(any(test, not(any(target_os = "linux", target_os = "windows"))))]
pub(super) struct UnavailableStore;

#[cfg(any(test, not(any(target_os = "linux", target_os = "windows"))))]
impl Store for UnavailableStore {
    fn read(&self, _: &str) -> Result<Option<Vec<u8>>, ()> {
        Err(())
    }

    fn write(&self, _: &str, _: &[u8]) -> Result<(), ()> {
        Err(())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
impl Store for SystemStore {
    fn read(&self, reference: &str) -> Result<Option<Vec<u8>>, ()> {
        UnavailableStore.read(reference)
    }

    fn write(&self, reference: &str, secret: &[u8]) -> Result<(), ()> {
        UnavailableStore.write(reference, secret)
    }
}

pub(super) fn import(
    attempt: &Path,
    staging: &Path,
    profile_id: &str,
    desired: &[Desired<'_>],
    store: &impl Store,
) -> Result<usize, ProfileError> {
    let path = attempt.join(INTENT_FILE);
    let mut intent = load_intent(&path, profile_id)?;
    let mut entries = BTreeMap::new();
    for item in desired {
        if matches!(item, Desired::Reconfigure(_)) {
            entries.insert(
                item.purpose(),
                pending(PendingReason::RequiresConfiguration),
            );
        } else {
            intent
                .references
                .entry(item.purpose())
                .or_insert_with(|| item.purpose().reference(profile_id));
        }
    }

    // The intent must survive interruption before the first vault operation.
    if !intent.references.is_empty() {
        write_json(&path, &intent)?;
        if load_intent(&path, profile_id)? != intent {
            return Err(ProfileError::DurabilityUncertain);
        }
        if attempt != staging {
            write_json(&staging.join(INTENT_FILE), &intent)?;
        }
    }
    for (purpose, reference) in intent.references {
        let item = desired.iter().find(|item| item.purpose() == purpose);
        let credential = match item {
            Some(Desired::Reconfigure(_)) => pending(PendingReason::RequiresConfiguration),
            Some(item) => match item.secret() {
                Some(secret) => verify(store, reference, &secret),
                None => pending(PendingReason::RequiresConfiguration),
            },
            None => pending(PendingReason::SourceCredentialMissing),
        };
        entries.insert(purpose, credential);
    }

    let pending_count = entries
        .values()
        .filter(|entry| matches!(entry, Credential::Pending { .. }))
        .count();
    write_json(
        &staging.join("credentials.json"),
        &Credentials {
            schema_version: 1,
            legacy_plaintext: !desired.is_empty(),
            entries,
        },
    )?;
    Ok(pending_count)
}

pub(super) fn finish_staging(attempt: &Path) {
    let _ = std::fs::remove_file(attempt.join(INTENT_FILE));
}

pub(super) fn has_intent(attempt: &Path, profile_id: &str) -> Result<bool, ProfileError> {
    Ok(!load_intent(&attempt.join(INTENT_FILE), profile_id)?
        .references
        .is_empty())
}

fn pending(reason: PendingReason) -> Credential {
    Credential::Pending { reason }
}

fn verify(store: &impl Store, reference: String, desired: &[u8]) -> Credential {
    match store.read(&reference) {
        Ok(Some(actual)) if actual == desired => return Credential::Available { reference },
        Ok(Some(_)) => return pending(PendingReason::CredentialConflict),
        Err(()) => return pending(PendingReason::VaultUnavailable),
        Ok(None) => {}
    }
    if store.write(&reference, desired).is_err() {
        return pending(PendingReason::VaultUnavailable);
    }
    match store.read(&reference) {
        Ok(Some(actual)) if actual == desired => Credential::Available { reference },
        Ok(Some(_)) => pending(PendingReason::CredentialConflict),
        Ok(None) | Err(()) => pending(PendingReason::VaultUnavailable),
    }
}

fn load_intent(path: &Path, profile_id: &str) -> Result<Intent, ProfileError> {
    let file = match open_regular(path) {
        Ok(file) => file,
        Err(error) => match error.code {
            ErrorCode::NotFound => {
                return Ok(Intent {
                    schema_version: 1,
                    references: BTreeMap::new(),
                });
            }
            ErrorCode::AccessDenied => return Err(ProfileError::AccessDenied),
            _ => return Err(ProfileError::InvalidRecord),
        },
    };
    let mut bytes = Vec::new();
    file.take(INTENT_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ProfileError::Unavailable)?;
    if bytes.len() as u64 > INTENT_LIMIT {
        return Err(ProfileError::TooLarge);
    }
    let intent: Intent = serde_json::from_slice(&bytes).map_err(|_| ProfileError::InvalidRecord)?;
    if intent.schema_version > 1 {
        return Err(ProfileError::FutureVersion);
    }
    if intent.schema_version != 1
        || intent
            .references
            .iter()
            .any(|(purpose, reference)| purpose.reference(profile_id) != *reference)
    {
        return Err(ProfileError::InvalidRecord);
    }
    Ok(intent)
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, collections::BTreeMap, fs};

    use super::*;

    struct TestStore<'a> {
        staging: &'a Path,
        values: RefCell<BTreeMap<String, Vec<u8>>>,
        written_value: Option<&'static [u8]>,
        stop_after_write: bool,
        unavailable: bool,
    }

    impl Store for TestStore<'_> {
        fn read(&self, reference: &str) -> Result<Option<Vec<u8>>, ()> {
            if self.unavailable {
                return Err(());
            }
            Ok(self.values.borrow().get(reference).cloned())
        }

        fn write(&self, reference: &str, value: &[u8]) -> Result<(), ()> {
            assert!(self.staging.join(INTENT_FILE).is_file());
            self.values.borrow_mut().insert(
                reference.to_owned(),
                self.written_value.unwrap_or(value).to_vec(),
            );
            assert!(!self.stop_after_write, "fixture interruption");
            Ok(())
        }
    }

    #[test]
    fn interruption_reuses_one_intent_and_preserves_conflicting_secret() {
        let dir = tempfile::tempdir().unwrap();
        let fixture_value = "fixture-value";
        let credentials = [Desired::SteamGridDb(fixture_value)];
        let mut vault = TestStore {
            staging: dir.path(),
            values: RefCell::default(),
            written_value: None,
            stop_after_write: true,
            unavailable: false,
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            import(dir.path(), dir.path(), "profile-a", &credentials, &vault)
        }));
        assert!(result.is_err());
        assert!(!dir.path().join("credentials.json").exists());
        assert_eq!(vault.values.borrow().len(), 1);

        vault.stop_after_write = false;
        assert_eq!(
            import(dir.path(), dir.path(), "profile-a", &credentials, &vault).unwrap(),
            0
        );
        let published = fs::read_to_string(dir.path().join("credentials.json")).unwrap();
        let intent = fs::read_to_string(dir.path().join(INTENT_FILE)).unwrap();
        assert!(!published.contains(fixture_value));
        assert!(!intent.contains(fixture_value));
        assert!(published.contains("available"));

        let changed = [Desired::SteamGridDb("different-value")];
        assert_eq!(
            import(dir.path(), dir.path(), "profile-a", &changed, &vault).unwrap(),
            1
        );
        assert_eq!(
            vault.values.borrow().values().next().unwrap(),
            fixture_value.as_bytes()
        );
        assert_eq!(vault.values.borrow().len(), 1);
        assert_ne!(
            Purpose::SteamGridDb.reference("profile-a"),
            Purpose::SteamGridDb.reference("profile-b")
        );
    }

    #[test]
    fn an_inaccessible_vault_publishes_only_pending_state() {
        let dir = tempfile::tempdir().unwrap();
        let vault = TestStore {
            staging: dir.path(),
            values: RefCell::default(),
            written_value: None,
            stop_after_write: false,
            unavailable: true,
        };
        let credentials = [Desired::Proxy {
            username: Some("fixture-account"),
            password: Some("fixture-value"),
        }];
        assert_eq!(
            import(dir.path(), dir.path(), "profile-b", &credentials, &vault).unwrap(),
            1
        );
        let published = fs::read_to_string(dir.path().join("credentials.json")).unwrap();
        assert!(published.contains("vaultUnavailable"));
        assert!(!published.contains("fixture-"));
        assert!(vault.values.borrow().is_empty());
    }

    #[test]
    fn only_matching_readback_publishes_the_vault_reference() {
        for (written_value, expected_state, pending) in [
            (None, "available", 0),
            (Some(&b"different fixture value"[..]), "pending", 1),
        ] {
            let attempt = tempfile::tempdir().unwrap();
            let payload = tempfile::tempdir().unwrap();
            let vault = TestStore {
                staging: attempt.path(),
                values: RefCell::default(),
                written_value,
                stop_after_write: false,
                unavailable: false,
            };
            let credentials = [Desired::SteamGridDb("fixture-value")];
            assert_eq!(
                import(
                    attempt.path(),
                    payload.path(),
                    "profile-c",
                    &credentials,
                    &vault
                )
                .unwrap(),
                pending
            );
            let published: serde_json::Value =
                super::super::storage::read_json(&payload.path().join("credentials.json")).unwrap();
            assert_eq!(published["legacyPlaintext"], true);
            let entry = &published["entries"]["steamGridDb"];
            assert_eq!(entry["state"], expected_state);
            let reference = Purpose::SteamGridDb.reference("profile-c");
            if pending == 0 {
                assert_eq!(entry["reference"], reference);
            } else {
                assert_eq!(entry["reason"], "credentialConflict");
                assert!(entry.get("reference").is_none());
            }
            assert_eq!(
                fs::read(attempt.path().join(INTENT_FILE)).unwrap(),
                fs::read(payload.path().join(INTENT_FILE)).unwrap()
            );
            assert_eq!(vault.values.borrow().len(), 1);
        }
    }
}
