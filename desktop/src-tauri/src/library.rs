use std::{
    collections::HashSet,
    io::{ErrorKind, Read},
    path::PathBuf,
};

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::historical::{self, HistoricalGame};

const MAX_BYTES: u64 = 16 * 1024 * 1024;
const MAX_RECORDS: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    SourceRequired,
    InvalidSource,
    NotFound,
    AccessDenied,
    InvalidJson,
    InvalidRecord,
    TooLarge,
    Unavailable,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryError {
    pub code: ErrorCode,
    phase: &'static str,
    recovery_action: &'static str,
}

impl From<ErrorCode> for LibraryError {
    fn from(code: ErrorCode) -> Self {
        use ErrorCode::*;

        let (phase, recovery_action) = match code {
            SourceRequired | InvalidSource => ("selectSource", "selectCopy"),
            NotFound | Unavailable => ("read", "retry"),
            AccessDenied => ("read", "checkAccess"),
            TooLarge => ("read", "selectCopy"),
            InvalidJson | InvalidRecord => ("decode", "selectCopy"),
        };
        Self {
            code,
            phase,
            recovery_action,
        }
    }
}

impl From<std::io::Error> for LibraryError {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => ErrorCode::NotFound,
            ErrorKind::PermissionDenied => ErrorCode::AccessDenied,
            _ => ErrorCode::Unavailable,
        }
        .into()
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    /// An opaque revision of the bytes read, including any UTF-8 BOM.
    pub revision: String,
    /// File order, including hidden entries and duplicates.
    pub games: Vec<Game>,
    pub warnings: Vec<LibraryWarning>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub name: String,
    pub platform: Platform,
    pub legacy_platform: i32,
    pub install_path: String,
    pub executable_path: String,
    pub cover_image_url: Option<String>,
    pub icon_image_path: Option<String>,
    pub is_hidden: bool,
    pub is_favorite: bool,
    pub display_order: i32,
    pub frame_generation_settings: Option<historical::FrameGenerationSettings>,
    pub upscaling_quality_settings: Option<historical::UpscalingQualitySettings>,
    pub output_upscaler_settings: Option<historical::OutputUpscalerSettings>,
    pub historical_optiscaler_installed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Platform {
    Steam,
    Epic,
    Gog,
    Xbox,
    Ea,
    BattleNet,
    Ubisoft,
    Lutris,
    Manual,
    Custom,
    Unknown,
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "code",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LibraryWarning {
    UnknownPlatform { record_index: usize },
    DuplicateId { record_index: usize },
    MissingId { record_index: usize },
}

#[derive(Clone)]
pub struct LibrarySource(Option<PathBuf>);

impl LibrarySource {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self(path)
    }

    pub fn load(&self) -> Result<LibrarySnapshot, LibraryError> {
        let path = self.0.as_deref().ok_or(ErrorCode::SourceRequired)?;
        if !path.is_absolute() || path.file_name() != Some("games.json".as_ref()) {
            return Err(ErrorCode::InvalidSource.into());
        }
        let file = historical::open_regular(path)?;
        load_snapshot(file)
    }
}

fn load_snapshot(reader: impl Read) -> Result<LibrarySnapshot, LibraryError> {
    let mut bytes = Vec::new();
    reader.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(ErrorCode::TooLarge.into());
    }

    let json = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    let json = std::str::from_utf8(json).map_err(|_| ErrorCode::InvalidJson)?;
    // Decode syntax before interpreting the records, even when a malformed document
    // starts with a type error. Ignored fields never cross the IPC boundary.
    serde_json::from_str::<serde::de::IgnoredAny>(json).map_err(|_| ErrorCode::InvalidJson)?;
    let records: BoundedRecords =
        serde_json::from_str(json).map_err(|_| ErrorCode::InvalidRecord)?;
    let records = records.0?;

    let mut games = Vec::with_capacity(records.len());
    for raw in records {
        let record: HistoricalGame =
            historical::decode_object(raw).map_err(|_| ErrorCode::InvalidRecord)?;
        let platform = record.platform();
        games.push(record.into_game(platform));
    }
    let warnings = warnings(&games);

    Ok(LibrarySnapshot {
        revision: Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
        games,
        warnings,
    })
}

pub(crate) fn warnings<'a>(games: impl IntoIterator<Item = &'a Game>) -> Vec<LibraryWarning> {
    let mut warnings = Vec::new();
    let mut seen = HashSet::new();
    for (record_index, game) in games.into_iter().enumerate() {
        if game.platform == Platform::Unknown {
            warnings.push(LibraryWarning::UnknownPlatform { record_index });
        }
        let namespace = (game.platform == Platform::Unknown).then_some(game.legacy_platform);
        if game.id.trim().is_empty() {
            warnings.push(LibraryWarning::MissingId { record_index });
        } else if !seen.insert((game.platform, namespace, &game.id)) {
            warnings.push(LibraryWarning::DuplicateId { record_index });
        }
    }
    warnings
}

#[derive(Deserialize)]
struct BoundedRecords<'a>(
    #[serde(borrow, deserialize_with = "read_bounded_records")] RecordList<'a>,
);

type RecordList<'a> = Result<Vec<&'a RawValue>, ErrorCode>;

fn read_bounded_records<'de, D>(deserializer: D) -> Result<RecordList<'de>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct RecordsVisitor;

    impl<'de> serde::de::Visitor<'de> for RecordsVisitor {
        type Value = RecordList<'de>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("an array of historical game records")
        }

        fn visit_seq<S>(self, mut items: S) -> Result<Self::Value, S::Error>
        where
            S: serde::de::SeqAccess<'de>,
        {
            let mut records = Vec::new();
            while let Some(record) = items.next_element()? {
                if records.len() == MAX_RECORDS {
                    while items.next_element::<serde::de::IgnoredAny>()?.is_some() {}
                    return Ok(Err(ErrorCode::TooLarge));
                }
                records.push(record);
            }
            Ok(Ok(records))
        }
    }

    deserializer.deserialize_seq(RecordsVisitor)
}
