use std::{
    fs::{self, File, Metadata, OpenOptions},
    io::{self, ErrorKind, Read, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::ProfileError;
use crate::historical;

const MAX_JSON: usize = 64 * 1024 * 1024;

pub(super) fn existing_dir(path: &Path) -> Result<bool, ProfileError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !is_link(&metadata) => Ok(true),
        Ok(_) => Err(ProfileError::InvalidSource),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn is_link(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}

pub(super) fn physical_path(path: &Path) -> Result<PathBuf, ProfileError> {
    match fs::canonicalize(path) {
        Ok(path) => Ok(path),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            match fs::symlink_metadata(path) {
                Ok(_) => return Err(ProfileError::InvalidSource),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
            let parent = path.parent().ok_or(ProfileError::InvalidSource)?;
            let name = path.file_name().ok_or(ProfileError::InvalidSource)?;
            Ok(physical_path(parent)?.join(name))
        }
        Err(error) => Err(error.into()),
    }
}

pub(super) fn disjoint(first: &Path, second: &Path) -> bool {
    fn contains(path: &Path, prefix: &Path) -> bool {
        let mut path = path.components();
        prefix.components().all(|part| {
            path.next().is_some_and(|component| {
                #[cfg(windows)]
                {
                    component.as_os_str().eq_ignore_ascii_case(part.as_os_str())
                }
                #[cfg(not(windows))]
                {
                    component == part
                }
            })
        })
    }
    !contains(first, second) && !contains(second, first)
}

pub(super) fn acquire(path: &Path) -> Result<File, ProfileError> {
    if let Ok(metadata) = fs::symlink_metadata(path) {
        historical::ensure_regular(&metadata)?;
    }
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = options.open(path)?;
    historical::ensure_regular(&file.metadata()?)?;
    file.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => ProfileError::ProfileBusy,
        std::fs::TryLockError::Error(error) => error.into(),
    })?;
    Ok(file)
}

pub(super) fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, ProfileError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Version {
        schema_version: u32,
    }

    let file = historical::open_regular(path)?;
    let mut bytes = Vec::new();
    file.take(MAX_JSON as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_JSON {
        return Err(ProfileError::TooLarge);
    }
    let version = serde_json::from_slice::<Version>(&bytes).map_err(decode_error)?;
    if version.schema_version > super::SCHEMA_VERSION {
        return Err(ProfileError::FutureVersion);
    }
    if version.schema_version != super::SCHEMA_VERSION {
        return Err(ProfileError::InvalidRecord);
    }
    serde_json::from_slice(&bytes).map_err(decode_error)
}

fn decode_error(error: serde_json::Error) -> ProfileError {
    if error.is_syntax() || error.is_eof() {
        ProfileError::InvalidJson
    } else {
        ProfileError::InvalidRecord
    }
}

pub(super) fn write_json(path: &Path, value: &impl Serialize) -> Result<(), ProfileError> {
    let parent = path.parent().ok_or(ProfileError::InvalidSource)?;
    let bytes = serde_json::to_vec(value).map_err(|_| ProfileError::InvalidRecord)?;
    if bytes.len() > MAX_JSON {
        return Err(ProfileError::TooLarge);
    }
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(&bytes)?;
    temporary.as_file().sync_all()?;
    publish(temporary.path(), path, true)
}

pub(super) fn sync_staging(path: &Path) -> Result<(), ProfileError> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let metadata = fs::symlink_metadata(entry.path())?;
        if metadata.is_dir() && !is_link(&metadata) {
            sync_staging(&entry.path())?;
        } else {
            historical::ensure_regular(&metadata)?;
        }
    }
    sync_dir(path)?;
    Ok(())
}

pub(super) fn publish(
    source: &Path,
    destination: &Path,
    replace: bool,
) -> Result<(), ProfileError> {
    let source_parent = source.parent().ok_or(ProfileError::InvalidSource)?;
    let destination_parent = destination.parent().ok_or(ProfileError::InvalidSource)?;
    #[cfg(test)]
    tests::publication_fault(destination, false)?;
    move_same_volume(source, destination, replace)?;
    #[cfg(test)]
    tests::publication_fault(destination, true)?;
    sync_dir(destination_parent).map_err(|_| ProfileError::DurabilityUncertain)?;
    if source_parent != destination_parent {
        sync_dir(source_parent).map_err(|_| ProfileError::DurabilityUncertain)?;
    }
    Ok(())
}

#[cfg(unix)]
fn sync_dir(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

#[cfg(windows)]
fn sync_dir(_path: &Path) -> io::Result<()> {
    // Directory publication is synchronous through MoveFileExW with WRITE_THROUGH.
    Ok(())
}

#[cfg(target_os = "linux")]
fn move_same_volume(source: &Path, destination: &Path, replace: bool) -> io::Result<()> {
    if replace {
        return fs::rename(source, destination);
    }
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, source, CWD, destination, RenameFlags::NOREPLACE)?;
    Ok(())
}

#[cfg(all(unix, not(target_os = "linux")))]
fn move_same_volume(source: &Path, destination: &Path, replace: bool) -> io::Result<()> {
    if !replace {
        return Err(io::Error::from(ErrorKind::Unsupported));
    }
    fs::rename(source, destination)
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn move_same_volume(source: &Path, destination: &Path, replace: bool) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    fn wide_path(path: &Path) -> io::Result<Vec<u16>> {
        let mut units: Vec<_> = path.as_os_str().encode_wide().collect();
        if units.contains(&0) {
            return Err(io::Error::from(ErrorKind::InvalidInput));
        }
        units.push(0);
        Ok(units)
    }

    let source = wide_path(source)?;
    let destination = wide_path(destination)?;
    let mut flags = MOVEFILE_WRITE_THROUGH;
    if replace {
        flags |= MOVEFILE_REPLACE_EXISTING;
    }
    // SAFETY: both buffers are owned, NUL-terminated UTF-16 paths alive for the call.
    // No cross-volume copy is requested and the API neither writes nor retains the buffers.
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), flags) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, process::Command};

    use super::*;
    use crate::profile::ProfileStore;

    thread_local! {
        static PUBLICATION_FAULT: RefCell<Option<(PathBuf, &'static str)>> = const { RefCell::new(None) };
    }

    pub(super) fn publication_fault(path: &Path, moved: bool) -> Result<(), ProfileError> {
        PUBLICATION_FAULT.with_borrow(|fault| {
            let Some((_, mode)) = fault
                .as_ref()
                .filter(|(destination, _)| destination == path)
            else {
                return Ok(());
            };
            match (*mode, moved) {
                ("space", false) => Err(io::Error::from(ErrorKind::StorageFull).into()),
                ("denied", false) => Err(io::Error::from(ErrorKind::PermissionDenied).into()),
                ("before", false) | ("after", true) => std::process::exit(73),
                _ => Ok(()),
            }
        })
    }

    #[test]
    fn import_recovers_after_storage_failure_or_process_exit_at_publication() {
        for mode in ["space", "denied", "before", "after"] {
            let temporary = tempfile::tempdir().unwrap();
            let parent = fs::canonicalize(temporary.path()).unwrap();
            let root = parent.join("native");
            let origin = parent.join("legacy");
            fs::create_dir(&origin).unwrap();
            fs::write(origin.join("games.json"), b"[]").unwrap();
            let child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "profile::storage::tests::run_import_with_publication_fault",
                ])
                .env("OPTISCALER_TEST_PUBLICATION_ROOT", &parent)
                .env("OPTISCALER_TEST_PUBLICATION_MODE", mode)
                .output()
                .unwrap();
            let expected_exit = if matches!(mode, "before" | "after") {
                73
            } else {
                0
            };
            assert_eq!(
                child.status.code(),
                Some(expected_exit),
                "{}",
                String::from_utf8_lossy(&child.stdout)
            );
            let store = ProfileStore::new(root, origin.clone());
            let published = store.snapshot().unwrap();
            if mode == "after" {
                assert!(published.unwrap().games.is_empty());
                assert_eq!(
                    store.import(None).unwrap_err(),
                    ProfileError::AlreadyImported
                );
            } else {
                assert!(published.is_none());
                assert!(store.import(None).unwrap().games.is_empty());
            }
            assert_eq!(fs::read(origin.join("games.json")).unwrap(), b"[]");
        }
    }

    #[test]
    fn run_import_with_publication_fault() {
        let Some(parent) = std::env::var_os("OPTISCALER_TEST_PUBLICATION_ROOT").map(PathBuf::from)
        else {
            return;
        };
        let mode = match std::env::var("OPTISCALER_TEST_PUBLICATION_MODE").as_deref() {
            Ok("before") => "before",
            Ok("after") => "after",
            Ok("space") => "space",
            Ok("denied") => "denied",
            _ => panic!("missing publication mode"),
        };
        let root = parent.join("native");
        PUBLICATION_FAULT.set(Some((root.clone(), mode)));
        let store = ProfileStore::new(root, parent.join("legacy"));
        let result = store.import(None);
        let expected = match mode {
            "space" => ProfileError::Unavailable,
            "denied" => ProfileError::AccessDenied,
            _ => panic!("process exit was not injected"),
        };
        assert_eq!(result.unwrap_err(), expected);
    }
}
