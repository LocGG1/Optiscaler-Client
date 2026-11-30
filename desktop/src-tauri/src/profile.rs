use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::historical;
use crate::library::{
    self, ErrorCode, Game, LibraryError, LibrarySnapshot, LibrarySource, LibraryWarning, Platform,
};

mod import;
mod storage;
mod vault;

use storage::{disjoint, existing_dir, physical_path, read_json, write_json};

const SCHEMA_VERSION: u32 = 1;
const MAX_GAMES: usize = 10_000;
const LIBRARY: &str = "library.json";
const PROFILE: &str = "profile.json";
const SETTINGS: &str = "settings.json";

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "code", rename_all = "camelCase")]
pub enum ProfileError {
    InvalidSource,
    NotFound,
    AccessDenied,
    InvalidJson,
    InvalidRecord,
    TooLarge,
    Unavailable,
    SourceChanged,
    FutureVersion,
    ProfileBusy,
    Conflict { revision: String },
    InvalidChange,
    ProfileMissing,
    AlreadyImported,
    DurabilityUncertain,
}

impl From<std::io::Error> for ProfileError {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::PermissionDenied => Self::AccessDenied,
            _ => Self::Unavailable,
        }
    }
}

impl From<LibraryError> for ProfileError {
    fn from(error: LibraryError) -> Self {
        match error.code {
            ErrorCode::SourceRequired | ErrorCode::InvalidSource => Self::InvalidSource,
            ErrorCode::NotFound => Self::NotFound,
            ErrorCode::AccessDenied => Self::AccessDenied,
            ErrorCode::InvalidJson => Self::InvalidJson,
            ErrorCode::InvalidRecord => Self::InvalidRecord,
            ErrorCode::TooLarge => Self::TooLarge,
            ErrorCode::Unavailable => Self::Unavailable,
        }
    }
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub games: usize,
    pub profiles: usize,
    pub media: usize,
    pub preferences: usize,
    pub pending_credentials: usize,
    #[serde(default)]
    pub legacy_plaintext: bool,
    pub incompatible: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSnapshot {
    pub revision: String,
    pub games: Vec<NativeGame>,
    pub warnings: Vec<LibraryWarning>,
    pub import_summary: ImportSummary,
    pub language: Option<String>,
    pub show_only_favorites: bool,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct LibraryPreferences {
    language: Option<String>,
    show_only_favorites: bool,
}

#[derive(Deserialize)]
struct Settings {
    preferences: LibraryPreferences,
}

#[derive(Debug, Serialize)]
pub struct NativeGame {
    pub key: Uuid,
    #[serde(flatten)]
    pub game: Game,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum LibraryChange {
    Favorite { key: Uuid, value: bool },
    Hidden { key: Uuid, value: bool },
    Rename { key: Uuid, name: String },
    Remove { key: Uuid },
    Add { name: String },
    Reorder { keys: Vec<Uuid> },
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    schema_version: u32,
    id: Uuid,
    source: Option<OsString>,
    import_summary: Option<ImportSummary>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeLibrary {
    schema_version: u32,
    revision: Uuid,
    games: Vec<GameRecord>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct GameRecord {
    key: Uuid,
    game: Game,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_path: Option<OsString>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_executable: Option<OsString>,
}

pub struct ProfileStore {
    root: PathBuf,
    legacy: PathBuf,
    lease: Mutex<Option<Lease>>,
}

struct Lease {
    root: PathBuf,
    _file: File,
}

impl ProfileStore {
    pub fn new(root: PathBuf, legacy: PathBuf) -> Self {
        Self {
            root,
            legacy,
            lease: Mutex::new(None),
        }
    }

    pub fn snapshot(&self) -> Result<Option<NativeSnapshot>, ProfileError> {
        let mut lease = self.lease()?;
        let root = self.locate_root()?;
        if !existing_dir(&root)? {
            return Ok(None);
        }
        self.acquire(&root, &mut lease)?;
        let (profile, preferences, library) = load(&root)?;
        Ok(Some(library.into_snapshot(profile, preferences)))
    }

    pub fn import(&self, source: Option<&Path>) -> Result<NativeSnapshot, ProfileError> {
        let mut lease = self.lease()?;
        let root = self.locate_root()?;
        let default_origin = std::path::absolute(&self.legacy)?;
        if !disjoint(&std::path::absolute(&self.root)?, &default_origin)
            || physical_path(&default_origin).is_ok_and(|legacy| !disjoint(&root, &legacy))
        {
            return Err(ProfileError::InvalidSource);
        }
        let origin = physical_path(&std::path::absolute(source.unwrap_or(&default_origin))?)?;
        let staging = sibling(&root, ".import")?;
        let lock = sibling(&root, ".lock")?;
        if !disjoint(&origin, &root) || !disjoint(&origin, &staging) || !disjoint(&origin, &lock) {
            return Err(ProfileError::InvalidSource);
        }

        if existing_dir(&root)? {
            return Err(ProfileError::AlreadyImported);
        }
        let origin_present = existing_dir(&origin)?;
        if !origin_present && source.is_some() {
            return Err(ProfileError::NotFound);
        }
        let (source_revision, mut games) = read_historical(&origin)?;
        self.acquire(&root, &mut lease)?;
        if existing_dir(&root)? {
            return Err(ProfileError::AlreadyImported);
        }

        let mut profile = prepare_staging(&staging, origin.as_os_str().to_owned())?;
        // Only the attempt identity and vault intent survive a retry. Rebuild the
        // publishable tree so removed historical assets cannot follow an old attempt.
        let payload = staging.join("payload");
        if existing_dir(&payload)? {
            fs::remove_dir_all(&payload)?;
        }
        fs::create_dir(&payload)?;
        let keys: Vec<_> = (0..games.len()).map(|_| Uuid::new_v4()).collect();
        let (summary, observed) = import::collect(
            &origin,
            &payload,
            &staging,
            &games,
            &keys,
            &profile.id.to_string(),
        )?;
        // Keep credential-bearing or opaque image URLs in the source. The UI never
        // obtains them from the native profile.
        for game in &mut games {
            if game
                .cover_image_url
                .as_deref()
                .is_some_and(|value| !import::safe_media_reference(value))
            {
                game.cover_image_url = None;
            }
            if game
                .icon_image_path
                .as_deref()
                .is_some_and(|value| !import::safe_media_reference(value))
            {
                game.icon_image_path = None;
            }
        }
        let library = NativeLibrary {
            schema_version: SCHEMA_VERSION,
            revision: Uuid::new_v4(),
            games: games
                .into_iter()
                .zip(keys)
                .map(|(game, key)| GameRecord {
                    key,
                    game,
                    native_path: None,
                    native_executable: None,
                })
                .collect(),
        };
        profile.import_summary = Some(summary);
        write_json(&payload.join(LIBRARY), &library)?;
        write_json(&payload.join(PROFILE), &profile)?;
        storage::sync_staging(&payload)?;
        let (profile, preferences, library) = load(&payload)?;

        if physical_path(&origin)? != origin
            || existing_dir(&origin)? != origin_present
            || read_historical(&origin)?.0 != source_revision
        {
            return Err(ProfileError::SourceChanged);
        }
        observed.verify()?;
        storage::publish(&payload, &root, false)?;
        vault::finish_staging(&staging);
        let _ = fs::remove_file(staging.join(PROFILE));
        let _ = fs::remove_dir(&staging);
        Ok(library.into_snapshot(profile, preferences))
    }

    pub fn change(
        &self,
        expected_revision: &str,
        change: LibraryChange,
        executable: Option<PathBuf>,
    ) -> Result<NativeSnapshot, ProfileError> {
        let mut lease = self.lease()?;
        let root = self.locate_root()?;
        if !existing_dir(&root)? {
            return Err(ProfileError::ProfileMissing);
        }
        self.acquire(&root, &mut lease)?;
        let (profile, preferences, mut library) = load(&root)?;
        if Uuid::parse_str(expected_revision).ok() != Some(library.revision) {
            return Err(ProfileError::Conflict {
                revision: library.revision.to_string(),
            });
        }
        library.apply(change, executable)?;
        library.revision = Uuid::new_v4();
        write_json(&root.join(LIBRARY), &library)?;
        Ok(library.into_snapshot(profile, preferences))
    }

    fn lease(&self) -> Result<MutexGuard<'_, Option<Lease>>, ProfileError> {
        self.lease.lock().map_err(|_| ProfileError::Unavailable)
    }

    fn locate_root(&self) -> Result<PathBuf, ProfileError> {
        existing_dir(&self.root)?;
        physical_path(&std::path::absolute(&self.root)?)
    }

    fn acquire(&self, root: &Path, lease: &mut Option<Lease>) -> Result<(), ProfileError> {
        if let Some(lease) = lease {
            return if lease.root == root {
                Ok(())
            } else {
                Err(ProfileError::InvalidSource)
            };
        }
        let parent = root.parent().ok_or(ProfileError::InvalidSource)?;
        fs::create_dir_all(parent)?;
        let lock = sibling(root, ".lock")?;
        let file = storage::acquire(&lock)?;
        *lease = Some(Lease {
            root: root.to_owned(),
            _file: file,
        });
        Ok(())
    }
}

fn sibling(root: &Path, suffix: &str) -> Result<PathBuf, ProfileError> {
    let mut name = OsString::from(".");
    name.push(root.file_name().ok_or(ProfileError::InvalidSource)?);
    name.push(suffix);
    Ok(root.with_file_name(name))
}

fn prepare_staging(staging: &Path, source: OsString) -> Result<Profile, ProfileError> {
    let profile = Profile {
        schema_version: SCHEMA_VERSION,
        id: Uuid::new_v4(),
        source: Some(source),
        import_summary: None,
    };
    if !existing_dir(staging)? {
        let parent = staging.parent().ok_or(ProfileError::InvalidSource)?;
        let temporary = tempfile::Builder::new()
            .prefix(".profile-start-")
            .tempdir_in(parent)?;
        write_json(&temporary.path().join(PROFILE), &profile)?;
        storage::publish(temporary.path(), staging, false)?;
        return Ok(profile);
    }
    let previous: Profile = read_json(&staging.join(PROFILE))?;
    if previous.id.is_nil() || previous.source.is_none() {
        return Err(ProfileError::InvalidRecord);
    }
    if previous.source == profile.source {
        return Ok(previous);
    }
    if vault::has_intent(staging, &previous.id.to_string())? {
        return Err(ProfileError::SourceChanged);
    }
    write_json(&staging.join(PROFILE), &profile)?;
    Ok(profile)
}

fn read_historical(origin: &Path) -> Result<(Option<String>, Vec<Game>), ProfileError> {
    match LibrarySource::new(Some(origin.join("games.json"))).load() {
        Ok(LibrarySnapshot {
            revision, games, ..
        }) => Ok((Some(revision), games)),
        Err(error) if error.code == ErrorCode::NotFound => Ok((None, Vec::new())),
        Err(error) => Err(error.into()),
    }
}

fn load(root: &Path) -> Result<(ImportSummary, LibraryPreferences, NativeLibrary), ProfileError> {
    let profile: Profile = read_json(&root.join(PROFILE))?;
    let summary = profile.import_summary.ok_or(ProfileError::InvalidRecord)?;
    let library: NativeLibrary = read_json(&root.join(LIBRARY))?;
    let mut keys = HashSet::new();
    if profile.id.is_nil()
        || profile.source.is_none()
        || library.revision.is_nil()
        || library.games.len() > MAX_GAMES
        || library
            .games
            .iter()
            .any(|record| record.key.is_nil() || !keys.insert(record.key))
    {
        return Err(ProfileError::InvalidRecord);
    }
    let preferences = match read_json::<Settings>(&root.join(SETTINGS)) {
        Ok(settings) => settings.preferences,
        Err(ProfileError::NotFound) => LibraryPreferences::default(),
        Err(error) => return Err(error),
    };
    Ok((summary, preferences, library))
}

fn checked_name(name: &str) -> Result<&str, ProfileError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 256 || name.chars().any(char::is_control) {
        return Err(ProfileError::InvalidChange);
    }
    Ok(name)
}

impl NativeLibrary {
    fn into_snapshot(
        self,
        import_summary: ImportSummary,
        preferences: LibraryPreferences,
    ) -> NativeSnapshot {
        let warnings = library::warnings(self.games.iter().map(|record| &record.game));
        NativeSnapshot {
            revision: self.revision.to_string(),
            games: self
                .games
                .into_iter()
                .map(|GameRecord { key, game, .. }| NativeGame { key, game })
                .collect(),
            warnings,
            import_summary,
            language: preferences.language,
            show_only_favorites: preferences.show_only_favorites,
        }
    }

    fn row(&self, key: Uuid) -> Result<usize, ProfileError> {
        self.games
            .iter()
            .position(|record| record.key == key)
            .ok_or(ProfileError::InvalidChange)
    }

    fn apply(
        &mut self,
        change: LibraryChange,
        executable: Option<PathBuf>,
    ) -> Result<(), ProfileError> {
        match change {
            LibraryChange::Favorite { key, value } => {
                let index = self.row(key)?;
                self.games[index].game.is_favorite = value;
            }
            LibraryChange::Hidden { key, value } => {
                let index = self.row(key)?;
                self.games[index].game.is_hidden = value;
            }
            LibraryChange::Rename { key, name } => {
                let index = self.row(key)?;
                self.games[index].game.name = checked_name(&name)?.to_owned();
            }
            LibraryChange::Remove { key } => {
                let index = self.row(key)?;
                self.games.remove(index);
            }
            LibraryChange::Add { name } => {
                self.add(&name, executable.ok_or(ProfileError::InvalidChange)?)?
            }
            LibraryChange::Reorder { keys } => self.reorder(keys)?,
        }
        Ok(())
    }

    fn add(&mut self, name: &str, executable: PathBuf) -> Result<(), ProfileError> {
        if !executable.is_absolute()
            || !executable
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        {
            return Err(ProfileError::InvalidChange);
        }
        if self.games.len() >= MAX_GAMES {
            return Err(ProfileError::TooLarge);
        }
        historical::open_regular(&executable)?;
        let default_name = executable
            .file_stem()
            .ok_or(ProfileError::InvalidChange)?
            .to_string_lossy();
        let name = checked_name(if name.trim().is_empty() {
            &default_name
        } else {
            name
        })?;
        let folder = executable.parent().ok_or(ProfileError::InvalidChange)?;
        let path = fs::canonicalize(folder)?;
        let executable = path.join(executable.file_name().ok_or(ProfileError::InvalidChange)?);
        if self.games.iter().any(|record| {
            let known = record
                .native_path
                .as_deref()
                .unwrap_or_else(|| record.game.install_path.as_ref());
            let known = Path::new(known);
            known == path
                || (known.is_absolute() && fs::canonicalize(known).is_ok_and(|known| known == path))
        }) {
            return Err(ProfileError::InvalidChange);
        }
        let key = Uuid::new_v4();
        let order = self
            .games
            .iter()
            .map(|record| record.game.display_order)
            .max()
            .unwrap_or(-1);
        self.games.push(GameRecord {
            key,
            game: Game {
                id: format!("Manual_{key}"),
                name: name.to_owned(),
                platform: Platform::Manual,
                legacy_platform: 8,
                install_path: path.to_string_lossy().into_owned(),
                executable_path: executable.to_string_lossy().into_owned(),
                cover_image_url: None,
                icon_image_path: None,
                is_hidden: false,
                is_favorite: false,
                display_order: order.saturating_add(1),
                frame_generation_settings: None,
                upscaling_quality_settings: None,
                output_upscaler_settings: None,
                historical_optiscaler_installed: false,
            },
            native_path: path.to_str().is_none().then(|| path.into_os_string()),
            native_executable: executable
                .to_str()
                .is_none()
                .then(|| executable.into_os_string()),
        });
        Ok(())
    }

    fn reorder(&mut self, keys: Vec<Uuid>) -> Result<(), ProfileError> {
        if !(2..=self.games.len()).contains(&keys.len()) {
            return Err(ProfileError::InvalidChange);
        }
        let selected: HashSet<_> = keys.iter().copied().collect();
        if selected.len() != keys.len() {
            return Err(ProfileError::InvalidChange);
        }
        let mut indexes: Vec<_> = (0..self.games.len()).collect();
        indexes.sort_by_key(|&index| (self.games[index].game.display_order, index));
        let mut slots = Vec::with_capacity(keys.len());
        let mut position = HashMap::with_capacity(keys.len());
        for (order, &index) in indexes.iter().enumerate() {
            let key = self.games[index].key;
            if selected.contains(&key) {
                position.insert(key, index);
                slots.push(order);
            }
        }
        if slots.len() != keys.len() {
            return Err(ProfileError::InvalidChange);
        }
        for (slot, key) in slots.into_iter().zip(keys) {
            indexes[slot] = position[&key];
        }
        for (order, index) in indexes.into_iter().enumerate() {
            self.games[index].game.display_order = order as i32;
        }
        Ok(())
    }
}
