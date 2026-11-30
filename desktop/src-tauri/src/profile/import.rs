use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs::{self, Metadata, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize, de};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    historical::open_regular,
    library::{ErrorCode, Game},
};

use super::{
    ImportSummary, ProfileError, SETTINGS,
    vault::{self, Desired, Purpose, Store},
    write_json,
};

const JSON_LIMIT: u64 = 2 * 1024 * 1024;
const IMAGE_LIMIT: u64 = 16 * 1024 * 1024;
const INI_LIMIT: u64 = 1024 * 1024;
const TOTAL_LIMIT: usize = 128 * 1024 * 1024;
const ENTRY_LIMIT: usize = 10_000;
const DEFAULT_PROFILE: &str = "OptiScaler Standard";

type Object = Map<String, Value>;
type Issues = BTreeMap<&'static str, usize>;

pub(super) fn collect<'a>(
    origin: &'a Path,
    staging: &Path,
    attempt: &Path,
    games: &[Game],
    game_keys: &[Uuid],
    profile_id: &str,
) -> Result<(ImportSummary, Source<'a>), ProfileError> {
    collect_with_store(
        origin,
        staging,
        attempt,
        games,
        game_keys,
        profile_id,
        &vault::SystemStore,
    )
}

fn collect_with_store<'a>(
    origin: &'a Path,
    staging: &Path,
    attempt: &Path,
    games: &[Game],
    game_keys: &[Uuid],
    profile_id: &str,
    store: &impl Store,
) -> Result<(ImportSummary, Source<'a>), ProfileError> {
    if games.len() != game_keys.len() {
        return Err(ProfileError::InvalidRecord);
    }
    let mut source = Source::new(origin);
    let mut issues = Issues::new();
    let config = source.object("config.json")?.unwrap_or_default();
    let (settings, credentials) = settings(&config, &mut issues)?;
    let (profiles, default, profile_count) =
        profiles(&mut source, staging, &settings, &mut issues)?;
    let mut ini_templates = BTreeMap::new();
    for name in ["OptiScaler.ini", "OptiScaler_example.ini"] {
        if let Some(asset) = copy_ini(&mut source, staging, Path::new(name), &mut issues)? {
            ini_templates.insert(name, asset);
        }
    }
    let (media, media_count) = media(&mut source, staging, games, game_keys, &mut issues)?;
    let historical = historical(&mut source, games, game_keys, &mut issues)?;

    write_document(
        &staging.join(SETTINGS),
        &json!({
            "schemaVersion": 1,
            "preferences": settings,
            "legacySources": "useBuiltInCatalog"
        }),
    )?;
    write_document(
        &staging.join("profiles.json"),
        &json!({
            "schemaVersion": 1,
            "default": default,
            "entries": profiles,
            "iniTemplates": ini_templates
        }),
    )?;
    write_document(
        &staging.join("media.json"),
        &json!({
            "schemaVersion": 1,
            "entries": media
        }),
    )?;
    write_document(
        &staging.join("historical.json"),
        &json!({
            "schemaVersion": 1,
            "references": historical,
            "issues": issues
        }),
    )?;
    source.verify()?;
    let pending_credentials = vault::import(attempt, staging, profile_id, &credentials, store)?;

    Ok((
        ImportSummary {
            games: games.len(),
            profiles: profile_count,
            media: media_count,
            preferences: settings.len(),
            pending_credentials,
            legacy_plaintext: !credentials.is_empty(),
            incompatible: issues.values().sum(),
        },
        source,
    ))
}

fn write_document(path: &Path, document: &Value) -> Result<(), ProfileError> {
    write_json(path, document)?;
    let actual: Value = super::storage::read_json(path)?;
    if actual != *document {
        return Err(ProfileError::DurabilityUncertain);
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Shape {
    Bool,
    Number,
    Text,
    OptionalText,
    OptionalNumber,
    Texts,
    Enum(i64),
}

impl Shape {
    fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Bool => value.is_boolean(),
            Self::Number => value.is_number(),
            Self::Text => value.as_str().is_some_and(safe_text),
            Self::OptionalText => value.is_null() || Self::Text.accepts(value),
            Self::OptionalNumber => value.is_null() || Self::Number.accepts(value),
            Self::Texts => value.as_array().is_some_and(|values| {
                values.len() <= ENTRY_LIMIT && values.iter().all(|value| Self::Text.accepts(value))
            }),
            Self::Enum(max) => value
                .as_i64()
                .is_some_and(|number| (0..=max).contains(&number)),
        }
    }
}

fn project(
    input: &Object,
    fields: &[(&str, Shape)],
    handled: &[&str],
    issues: &mut Issues,
    context: &'static str,
) -> Result<Object, ProfileError> {
    let mut output = Object::new();
    for (name, value) in input {
        if let Some((_, shape)) = fields.iter().find(|(field, _)| field == name) {
            if !shape.accepts(value) {
                return Err(ProfileError::InvalidRecord);
            }
            output.insert(name.clone(), value.clone());
        } else if !handled.contains(&name.as_str()) {
            issue(issues, context);
        }
    }
    Ok(output)
}

fn settings<'a>(
    config: &'a Object,
    issues: &mut Issues,
) -> Result<(Object, Vec<Desired<'a>>), ProfileError> {
    use Shape::*;
    const REPOSITORIES: &[&str] = &[
        "App",
        "OptiScaler",
        "OptiScalerBetas",
        "OptiScalerNightly",
        "Streamline",
        "OptiScalerExtras",
        "OptiScalerExtrasFp8",
        "Fakenvapi",
        "NukemFG",
        "OptiPatcher",
        "XeFGUnlock",
        "DlssEnablerMirror",
    ];
    const FIELDS: &[(&str, Shape)] = &[
        ("Language", Text),
        ("Debug", Bool),
        ("DefaultProfileName", Text),
        ("AnimationsEnabled", Bool),
        ("PreferGridView", Bool),
        ("HideGamesWithoutUpscaler", Bool),
        ("ShowOnlyInstalled", Bool),
        ("ShowOnlyFavorites", Bool),
        ("DefaultGpuId", OptionalText),
        ("HasShownInitialScanPrompt", Bool),
        ("HasCompletedInitialScan", Bool),
        ("ScanDriveRoots", Texts),
        ("WindowWidth", Number),
        ("WindowHeight", Number),
        ("WindowMaximized", Bool),
        ("WindowLeft", OptionalNumber),
        ("WindowTop", OptionalNumber),
        ("DefaultExtrasVersion", OptionalText),
        ("DefaultOptiScalerVersion", OptionalText),
        ("AutoLatestOptiScalerDefault", Bool),
        ("DefaultOptiScalerChannel", Text),
        ("DefaultOptiPatcherVersion", OptionalText),
        ("DefaultFakenvapiVersion", OptionalText),
        ("DefaultNukemFGVersion", OptionalText),
        ("ShowExperimentalFeatures", Bool),
        ("DefaultRenodxVersion", OptionalText),
        ("DefaultInjectionMethod", OptionalText),
        ("DefaultDxgiSpoofing", OptionalText),
        ("DefaultDlssNrOnAmdMode", Text),
        ("DefaultDlssNrOnAmdDanielVersion", OptionalText),
        ("DefaultDlssNrOnAmdWrapperVersion", OptionalText),
        ("DefaultAmdNrBridgeVersion", OptionalText),
        ("DefaultUpscalingCustomRatio", OptionalNumber),
        ("Fsr4SwapAskEveryTime", Bool),
        ("Fsr4SwapDefaultFileKeys", Texts),
        ("CustomOptiScalerVersions", Texts),
        ("CustomExtrasVersions", Texts),
        ("LastMigratedAppVersion", OptionalText),
        ("LastSeenAppVersion", OptionalText),
        ("HasSeenQuickTour", Bool),
        ("LastApiCheckTime", OptionalText),
        ("LastCompatListCheckTime", OptionalText),
        ("LastRenodxModsCheckTime", OptionalText),
        ("LastNotifiedUpdateVersion", OptionalText),
        ("UpdateNotificationDismissed", Bool),
        ("RenderingModePreference", Text),
        ("ForcedSoftwareRenderingActive", Bool),
        ("NotifiedAboutSoftwareRendering", Bool),
        ("RenderFpsLimit", Number),
    ];
    let handled = [
        "Network",
        "ScanSources",
        "ScanExclusions",
        "DefaultFrameGenerationSettings",
        "DefaultUpscalingQualityPreset",
        "DefaultOutputUpscalerBackend",
        "CustomExtrasVariants",
        "SteamGridDBApiKey",
        "LastCoverSearchApiKey",
        "RunInProgress",
        "UncleanShutdownStreak",
    ];
    let mut handled = Vec::from(handled);
    handled.extend(REPOSITORIES);
    let mut output = project(config, FIELDS, &handled, issues, "settings.unknownField")?;
    for name in REPOSITORIES {
        if config.get(*name).is_some_and(|repository| {
            // Legacy settings entries are retained in the source, with an explicit
            // review flag for each configured repository.
            repository.as_object().is_none_or(|repository| {
                repository.values().any(|value| value.as_str() != Some(""))
            })
        }) {
            issue(issues, "settings.repositoryRequiresReview");
        }
    }
    for (name, variants, reserved) in [
        ("DefaultUpscalingQualityPreset", QUALITY, None),
        ("DefaultOutputUpscalerBackend", BACKEND, None),
    ] {
        if let Some(value) = config.get(name) {
            output.insert(name.to_owned(), named_enum(value, variants, reserved)?);
        }
    }
    if let Some(input) = optional_object(config, "ScanSources")? {
        let mut scan = project(
            input,
            &[
                ("ScanSteam", Bool),
                ("ScanHeroic", Bool),
                ("ScanEpic", Bool),
                ("ScanGOG", Bool),
                ("ScanXbox", Bool),
                ("ScanEA", Bool),
                ("ScanUbisoft", Bool),
                ("ScanLutris", Bool),
                ("CustomFolders", Texts),
            ],
            &["UpscalerFilter"],
            issues,
            "scanSources.unknownField",
        )?;
        if let Some(filter) = input.get("UpscalerFilter") {
            scan.insert(
                "UpscalerFilter".into(),
                named_enum(
                    filter,
                    &["showAll", "hideWithoutUpscaler", "skipWithoutUpscaler"],
                    None,
                )?,
            );
        }
        output.insert("ScanSources".into(), scan.into());
    }
    if let Some(value) = config
        .get("ScanExclusions")
        .filter(|value| !value.is_null())
    {
        let exclusions = value.as_array().ok_or(ProfileError::InvalidRecord)?;
        let exclusions = exclusions
            .iter()
            .map(|exclusion| {
                project(
                    exclusion.as_object().ok_or(ProfileError::InvalidRecord)?,
                    &[
                        ("Name", Text),
                        ("PathSegment", Text),
                        ("PathRegex", OptionalText),
                    ],
                    &[],
                    issues,
                    "scanExclusions.unknownField",
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        output.insert("ScanExclusions".into(), json!(exclusions));
    }
    if let Some(input) = optional_object(config, "DefaultFrameGenerationSettings")? {
        let enums: [(&str, &[&str], Option<usize>); 4] = [
            (
                "Route",
                &[
                    "disabled",
                    "dlssGStreamline",
                    "nukem",
                    "fsr31Native",
                    "fsr30Native",
                    "optiFg",
                    "reserved",
                    "auto",
                ],
                Some(6),
            ),
            (
                "Output",
                &["auto", "fsrFg", "xeFg", "nukem", "dlssG", "dlssGWithNvngx"],
                None,
            ),
            (
                "MultiFrameMode",
                &["auto", "x2", "x3", "x4", "x5", "x6", "dynamic"],
                None,
            ),
            (
                "NvngxReplacement",
                &["none", "nukems", "ffx", "arturs", "combo"],
                None,
            ),
        ];
        let mut frame = project(
            input,
            &[
                ("AdvancedMode", Bool),
                ("DynamicTargetFps", OptionalNumber),
                ("AppliedAtUtc", OptionalText),
                ("DlssEnablerVersion", OptionalText),
                ("StreamlineVersion", OptionalText),
            ],
            &["Route", "Output", "MultiFrameMode", "NvngxReplacement"],
            issues,
            "frameGeneration.unknownField",
        )?;
        for (name, values, reserved) in enums {
            if let Some(value) = input.get(name) {
                frame.insert(name.to_owned(), named_enum(value, values, reserved)?);
            }
        }
        output.insert("DefaultFrameGenerationSettings".into(), frame.into());
    }
    if let Some(variants) = optional_object(config, "CustomExtrasVariants")? {
        let mut kept = Object::new();
        for (name, variant) in variants {
            if !safe_text(name) || !Shape::Enum(1).accepts(variant) {
                return Err(ProfileError::InvalidRecord);
            }
            kept.insert(name.clone(), named_enum(variant, &["int8", "fp8"], None)?);
        }
        output.insert("CustomExtrasVariants".into(), kept.into());
    }
    let mut credentials = Vec::new();
    if let Some(key) = optional_secret(config, "SteamGridDBApiKey")? {
        credentials.push(Desired::SteamGridDb(key));
    }
    if optional_secret(config, "LastCoverSearchApiKey")?.is_some() {
        issue(issues, "settings.lastCoverSearchApiKey");
        if credentials.is_empty() {
            credentials.push(Desired::Reconfigure(Purpose::SteamGridDb));
        }
    }
    if let Some(input) = optional_object(config, "Network")? {
        let mut network = project(
            input,
            &[
                ("UseSystemProxy", Bool),
                ("ProxyType", Text),
                ("ProxyPort", OptionalNumber),
                ("ProxyRequiresAuth", Bool),
            ],
            &["ProxyHost", "ProxyUsername", "ProxyPassword"],
            issues,
            "network.unknownField",
        )?;
        let host = optional_secret(input, "ProxyHost")?;
        if let Some(host) = host.filter(|host| valid_proxy_host(host)) {
            network.insert("ProxyHost".into(), json!(host));
        } else if host.is_some() {
            issue(issues, "network.proxyHostRequiresReview");
        }
        let username = optional_secret(input, "ProxyUsername")?;
        let password = optional_secret(input, "ProxyPassword")?;
        if username.is_some() || password.is_some() {
            credentials.push(Desired::Proxy { username, password });
        } else if host.is_some_and(|host| host.contains('@'))
            || input.get("ProxyRequiresAuth") == Some(&Value::Bool(true))
        {
            credentials.push(Desired::Reconfigure(Purpose::ProxyAuthentication));
        }
        output.insert("Network".into(), network.into());
    }
    Ok((output, credentials))
}

const QUALITY: &[&str] = &[
    "gameControlled",
    "nativeAa",
    "ultraQuality",
    "quality",
    "balanced",
    "performance",
    "ultraPerformance",
    "custom",
];
const BACKEND: &[&str] = &["default", "fsr2", "fsr3", "xeSS", "dlss", "fsr4"];

fn named_enum(
    value: &Value,
    names: &[&str],
    reserved: Option<usize>,
) -> Result<Value, ProfileError> {
    if value.is_null() {
        return Ok(Value::Null);
    }
    value
        .as_u64()
        .and_then(|index| usize::try_from(index).ok())
        .filter(|index| Some(*index) != reserved)
        .and_then(|index| names.get(index))
        .map(|name| json!(name))
        .ok_or(ProfileError::InvalidRecord)
}

fn optional_object<'a>(input: &'a Object, name: &str) -> Result<Option<&'a Object>, ProfileError> {
    input
        .get(name)
        .filter(|value| !value.is_null())
        .map(|value| value.as_object().ok_or(ProfileError::InvalidRecord))
        .transpose()
}

fn optional_secret<'a>(input: &'a Object, name: &str) -> Result<Option<&'a str>, ProfileError> {
    let text = input
        .get(name)
        .filter(|value| !value.is_null())
        .map(|value| value.as_str().ok_or(ProfileError::InvalidRecord))
        .transpose()?;
    Ok(text.filter(|value| !value.is_empty()))
}

fn valid_proxy_host(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b".-_:[]".contains(&byte))
}

fn safe_text(value: &str) -> bool {
    value.len() <= 8192
        && !value.contains('\0')
        && !value.contains("://")
        && !value.to_ascii_lowercase().starts_with("data:")
}

fn safe_ini_key(value: &str) -> bool {
    let key = value.to_ascii_lowercase();
    safe_text(value)
        && !value.contains(['\n', '\r', '=', '[', ']'])
        && ![
            "password",
            "credential",
            "token",
            "authorization",
            "apikey",
            "api_key",
            "api-key",
            "proxyuser",
            "steamgriddb",
            "secret",
            "passwd",
        ]
        .iter()
        .any(|sensitive| key.contains(sensitive))
}

fn issue(issues: &mut Issues, name: &'static str) {
    *issues.entry(name).or_default() += 1;
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    id: String,
    name: String,
    origin: &'static str,
    metadata: Object,
    overrides: BTreeMap<String, BTreeMap<String, String>>,
    ini: Option<String>,
}

fn profiles(
    source: &mut Source<'_>,
    staging: &Path,
    settings: &Object,
    issues: &mut Issues,
) -> Result<(Vec<Profile>, String, usize), ProfileError> {
    let mut profiles = Vec::new();
    let mut has_builtin_default = false;
    let mut legacy_default = None;
    for (directory, origin) in [
        ("Profiles/builtin", "builtin"),
        ("Profiles/custom", "custom"),
    ] {
        for path in source.list(directory)? {
            if !path
                .extension()
                .is_some_and(|suffix| suffix.eq_ignore_ascii_case("json"))
            {
                continue;
            }
            if path.file_name().is_some_and(|file| {
                origin == "builtin" && file.eq_ignore_ascii_case("Default.json")
            }) {
                legacy_default = Some(path);
                continue;
            }
            if let Some(entry) = profile(source, &path, origin, false, staging, issues)? {
                has_builtin_default |=
                    origin == "builtin" && entry.name.eq_ignore_ascii_case(DEFAULT_PROFILE);
                profiles.push(entry);
            }
        }
    }
    if !has_builtin_default {
        let path = legacy_default.unwrap_or_else(|| source.root.join("Profiles/Default.json"));
        if let Some(entry) = profile(source, &path, "builtin", true, staging, issues)? {
            profiles.insert(0, entry);
            has_builtin_default = true;
        }
    }
    let imported = profiles.len();
    if !has_builtin_default {
        profiles.insert(
            0,
            Profile {
                id: sha256_hex(DEFAULT_PROFILE.as_bytes()),
                name: DEFAULT_PROFILE.to_owned(),
                origin: "builtin",
                metadata: Object::new(),
                overrides: BTreeMap::new(),
                ini: None,
            },
        );
    }
    let selected_name = settings
        .get("DefaultProfileName")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_PROFILE);
    let mut matching = profiles
        .iter()
        .filter(|entry| entry.name.eq_ignore_ascii_case(selected_name));
    let selected = matching.next();
    let default = if selected.is_some() && matching.next().is_none() {
        selected
    } else {
        issue(issues, "profiles.defaultSelectionRequiresReview");
        profiles.iter().find(|entry| {
            entry.origin == "builtin" && entry.name.eq_ignore_ascii_case(DEFAULT_PROFILE)
        })
    };
    let id = default.ok_or(ProfileError::InvalidRecord)?.id.clone();
    Ok((profiles, id, imported))
}

fn profile(
    source: &mut Source<'_>,
    path: &Path,
    origin: &'static str,
    legacy_default: bool,
    staging: &Path,
    issues: &mut Issues,
) -> Result<Option<Profile>, ProfileError> {
    let Some(mut object) = source.object(path)? else {
        return Ok(None);
    };
    let metadata = project(
        &object,
        &[
            ("Description", Shape::Text),
            ("CreatedBy", Shape::Text),
            ("CreatedDate", Shape::Text),
        ],
        &["Name", "IsBuiltIn", "IniSettings"],
        issues,
        "profile.unknownField",
    )?;
    let name = if legacy_default || !object.contains_key("Name") {
        DEFAULT_PROFILE.to_owned()
    } else {
        object
            .get("Name")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty() && safe_text(name))
            .ok_or(ProfileError::InvalidRecord)?
            .to_owned()
    };
    let mut overrides = BTreeMap::new();
    if let Some(value) = object
        .remove("IniSettings")
        .filter(|value| !value.is_null())
    {
        let sections = value.as_object().ok_or(ProfileError::InvalidRecord)?;
        let mut section_names = BTreeSet::new();
        for (section, keys) in sections {
            if !safe_ini_key(section) {
                issue(issues, "profile.iniSectionRequiresReview");
                continue;
            }
            if !section_names.insert(section.to_ascii_lowercase()) {
                return Err(ProfileError::InvalidRecord);
            }
            let mut values = BTreeMap::new();
            let mut keys_seen = BTreeSet::new();
            for (key, value) in keys.as_object().ok_or(ProfileError::InvalidRecord)? {
                let value = value.as_str().ok_or(ProfileError::InvalidRecord)?;
                if !safe_ini_key(key) || !safe_text(value) || value.contains(['\r', '\n']) {
                    issue(issues, "profile.iniSettingRequiresReview");
                    continue;
                }
                if !keys_seen.insert(key.to_ascii_lowercase()) {
                    return Err(ProfileError::InvalidRecord);
                }
                values.insert(key.clone(), value.to_owned());
            }
            overrides.insert(section.clone(), values);
        }
    }
    let source_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(ProfileError::InvalidRecord)?;
    let id = sha256_hex(format!("{origin}/{source_name}").as_bytes());
    let ini = copy_ini(source, staging, &path.with_extension("ini"), issues)?;
    Ok(Some(Profile {
        id,
        name,
        origin,
        metadata,
        overrides,
        ini,
    }))
}

fn copy_ini(
    source: &mut Source<'_>,
    staging: &Path,
    path: &Path,
    issues: &mut Issues,
) -> Result<Option<String>, ProfileError> {
    let Some(bytes) = source.read(path, INI_LIMIT)? else {
        return Ok(None);
    };
    let valid = std::str::from_utf8(&bytes).is_ok_and(|text| {
        !text.contains("://")
            && !text.contains('\0')
            && text.lines().all(|line| {
                let line = line.trim_start();
                let setting = line.trim_start_matches([';', '#']).trim();
                setting
                    .split_once(['=', ':'])
                    .is_none_or(|(key, _)| safe_ini_key(key.trim()))
                    && setting
                        .strip_prefix('[')
                        .and_then(|section| section.strip_suffix(']'))
                        .is_none_or(safe_ini_key)
            })
    });
    if !valid {
        issue(issues, "profile.iniRequiresReview");
        return Ok(None);
    }
    write_blob(staging, "ini", &bytes).map(Some)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Media {
    game_key: Uuid,
    kind: &'static str,
    state: &'static str,
    location: Option<String>,
}

fn media(
    source: &mut Source<'_>,
    staging: &Path,
    games: &[Game],
    game_keys: &[Uuid],
    issues: &mut Issues,
) -> Result<(Vec<Media>, usize), ProfileError> {
    let mut media = Vec::new();
    let mut count = 0;
    for (game, game_key) in games.iter().zip(game_keys) {
        for (kind, original) in [
            ("cover", game.cover_image_url.as_deref()),
            ("icon", game.icon_image_path.as_deref()),
        ] {
            let Some(original) = original.filter(|value| !value.is_empty()) else {
                continue;
            };
            let mut entry = Media {
                game_key: *game_key,
                kind,
                state: "requiresReview",
                location: None,
            };
            if clean_http_url(original) {
                entry.state = "remotePending";
                entry.location = Some(original.to_owned());
            } else if safe_text(original)
                && valid_media_path(Path::new(original))
                && !foreign_media_path(original)
            {
                let path = source.absolute(original);
                if path.starts_with(staging) {
                    issue(issues, "media.invalidPath");
                } else {
                    match source.read(&path, IMAGE_LIMIT) {
                        Ok(Some(bytes)) => {
                            if let Some(kind) = image_type(&bytes) {
                                entry.state = "copiedUserMedia";
                                entry.location = Some(write_blob(staging, kind, &bytes)?);
                                count += 1;
                            } else {
                                issue(issues, "media.invalidType");
                            }
                        }
                        Ok(None) => {
                            entry.state = "localUnavailable";
                            entry.location = Some(original.to_owned());
                            issue(issues, "media.unavailable");
                        }
                        Err(
                            ProfileError::InvalidSource
                            | ProfileError::AccessDenied
                            | ProfileError::TooLarge,
                        ) => {
                            issue(issues, "media.unavailable");
                        }
                        Err(error) => return Err(error),
                    }
                }
            } else if safe_media_reference(original) {
                entry.state = "localUnavailable";
                entry.location = Some(original.to_owned());
                issue(issues, "media.unavailable");
            } else {
                issue(issues, "media.invalidReference");
            }
            media.push(entry);
        }
    }
    Ok((media, count))
}

pub(super) fn safe_media_reference(value: &str) -> bool {
    clean_http_url(value)
        || (safe_text(value) && (valid_media_path(Path::new(value)) || foreign_media_path(value)))
}

fn foreign_media_path(value: &str) -> bool {
    if cfg!(windows) {
        return value
            .strip_prefix('/')
            .is_some_and(|rest| !rest.is_empty() && rest.split('/').all(regular_component));
    }
    let bytes = value.as_bytes();
    let Some(rest) = (match bytes {
        [drive, b':', b'\\' | b'/', ..] if drive.is_ascii_alphabetic() => value.get(3..),
        _ => value
            .strip_prefix("\\\\")
            .filter(|rest| !rest.starts_with(['.', '?'])),
    }) else {
        return false;
    };
    !rest.is_empty() && rest.split(['\\', '/']).all(regular_component)
}

fn regular_component(value: &str) -> bool {
    !value.is_empty() && !matches!(value, "." | "..") && !value.contains([':', '?', '*'])
}

fn clean_http_url(value: &str) -> bool {
    value.split_once("://").is_some_and(|(scheme, rest)| {
        let authority = rest.split('/').next().unwrap_or_default();
        (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
            && !authority.is_empty()
            && valid_proxy_host(authority)
            && value.len() <= 4096
            && !value.chars().any(char::is_whitespace)
            && !value.contains(['@', '?', '#', '\\', '%'])
    })
}

fn valid_media_path(path: &Path) -> bool {
    path.file_name().is_some()
        && (cfg!(windows) || !path.as_os_str().to_string_lossy().starts_with('\\'))
        && path.components().all(|part| match part {
            Component::Normal(name) => name.to_str().is_some_and(|name| !name.contains(':')),
            Component::RootDir => path.is_absolute(),
            Component::Prefix(prefix) => {
                use std::path::Prefix;
                path.is_absolute()
                    && matches!(
                        prefix.kind(),
                        Prefix::Disk(_)
                            | Prefix::VerbatimDisk(_)
                            | Prefix::UNC(_, _)
                            | Prefix::VerbatimUNC(_, _)
                    )
            }
            Component::CurDir | Component::ParentDir => false,
        })
}

fn image_type(bytes: &[u8]) -> Option<&'static str> {
    // Check the format and its outer structure here. Decoding belongs to the
    // media consumer, which still needs to apply its own resource limits.
    if bytes.len() >= 57
        && bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")
        && bytes.ends_with(b"\0\0\0\0IEND\xae\x42\x60\x82")
    {
        Some("png")
    } else if bytes.len() >= 16
        && bytes.starts_with(b"\xff\xd8\xff")
        && bytes.ends_with(b"\xff\xd9")
    {
        Some("jpg")
    } else if bytes.len() >= 20
        && bytes.starts_with(b"RIFF")
        && bytes.get(8..12) == Some(b"WEBP")
        && little_endian_size(&bytes[4..8]) == bytes.len() - 8
    {
        Some("webp")
    } else if bytes.len() >= 26
        && bytes.starts_with(b"BM")
        && little_endian_size(&bytes[2..6]) == bytes.len()
        && (26..bytes.len()).contains(&little_endian_size(&bytes[10..14]))
    {
        Some("bmp")
    } else {
        None
    }
}

fn little_endian_size(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes.try_into().expect("four size bytes")) as usize
}

fn write_blob(staging: &Path, kind: &str, bytes: &[u8]) -> Result<String, ProfileError> {
    let digest = sha256_hex(bytes);
    let id = format!("asset-{digest}.{kind}");
    let path = staging.join(&id);
    let limit = bytes.len() as u64;
    if let Some(actual) = read_bytes(&path, limit)? {
        if actual == bytes {
            return Ok(id);
        }
        return Err(ProfileError::InvalidRecord);
    }
    let temporary = staging.join(format!(".{id}.partial"));
    if let Some(metadata) = metadata(&temporary)? {
        if !metadata.is_file() || is_link(&metadata) {
            return Err(ProfileError::InvalidSource);
        }
        fs::remove_file(&temporary).map_err(io_error)?;
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)
        .map_err(io_error)?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(io_error)?;
    drop(file);
    if read_bytes(&temporary, limit)?.as_deref() != Some(bytes) {
        return Err(ProfileError::DurabilityUncertain);
    }
    super::storage::publish(&temporary, &path, false)?;
    Ok(id)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn historical(
    source: &mut Source<'_>,
    games: &[Game],
    game_keys: &[Uuid],
    issues: &mut Issues,
) -> Result<Value, ProfileError> {
    let versions = source
        .object("versions.json")?
        .map(|input| {
            project(
                &input,
                &[
                    ("OptiScalerVersion", Shape::OptionalText),
                    ("FakenvapiVersion", Shape::OptionalText),
                    ("NukemFGVersion", Shape::OptionalText),
                ],
                &[],
                issues,
                "versions.unknownField",
            )
        })
        .transpose()?;
    let mut catalogs = Vec::new();
    for path in [
        "releases_cache.json",
        "extras_cache.json",
        "optipatcher_cache.json",
        "xefgunlock_cache.json",
        "fakenvapi_cache.json",
        "dlss_enabler_mirror_cache.json",
        "streamline_releases_cache.json",
        "renodx_cache.json",
        "compatibility_list_cache.json",
        "game_wiki_details_cache.json",
        "renodx_mods_cache.json",
        "analysis_cache.json",
        "analysis_cache_v2.json",
        "analysis_cache_v3.json",
    ] {
        if source.is_file(path)? {
            catalogs.push(path);
        }
    }
    let mut cache = Vec::new();
    for directory in [
        "OptiScaler",
        "Extras",
        "Fakenvapi",
        "NukemFG",
        "OptiPatcher",
        "XeFGUnlock",
        "Streamline",
        "DlssEnabler",
        "DlssgSm86",
        "Renodx",
    ] {
        let relative = Path::new("Cache").join(directory);
        let mut recorded_flat = false;
        for item in source.list(&relative)? {
            let Some(label) = item
                .file_name()
                .and_then(|name| name.to_str())
                .filter(|name| safe_text(name))
            else {
                issue(issues, "cache.labelRequiresReview");
                continue;
            };
            let Some(metadata) = metadata(&item)? else {
                return Err(ProfileError::SourceChanged);
            };
            if is_link(&metadata) {
                issue(issues, "cache.linkRequiresReview");
                continue;
            }
            if metadata.is_dir() {
                cache.push(json!({
                    "component": directory, "label": label, "relativePath": relative.join(label),
                    "status": "pendingValidation"
                }));
            } else if !recorded_flat
                && metadata.is_file()
                && ((directory == "Fakenvapi" && label.eq_ignore_ascii_case("nvapi64.dll"))
                    || (directory == "NukemFG"
                        && label.eq_ignore_ascii_case("dlssg_to_fsr3_amd_is_better.dll")))
            {
                recorded_flat = true;
                cache.push(json!({
                    "component": directory, "label": "default", "relativePath": relative,
                    "status": "pendingValidation"
                }));
            }
        }
    }
    let mut backups = Vec::new();
    for path in source.list("Backups")? {
        let Some(label) = path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| safe_text(name))
        else {
            issue(issues, "backups.labelRequiresReview");
            continue;
        };
        let Some(metadata) = metadata(&path)? else {
            return Err(ProfileError::SourceChanged);
        };
        if is_link(&metadata) {
            issue(issues, "backups.linkRequiresReview");
        } else if metadata.is_dir() {
            let relative = Path::new("Backups").join(label);
            let manifest = relative.join("manifest.json");
            backups.push(json!({
                "relativePath": relative,
                "manifest": source.is_file(&manifest)?.then_some(manifest)
            }));
        }
    }
    let mut sentinels = Vec::new();
    for (directory, suffix) in [("Covers", "nocover"), ("Icons", "noicon")] {
        for path in source.list(directory)? {
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(suffix))
            {
                continue;
            }
            if let Some(label) = path
                .file_name()
                .and_then(|name| name.to_str())
                .filter(|name| safe_text(name) && !name.contains(':'))
                && source.is_file(&path)?
            {
                sentinels.push(format!("{directory}/{label}"));
            } else {
                issue(issues, "media.sentinelRequiresReview");
            }
        }
    }
    let game_locations = games
        .iter()
        .zip(game_keys)
        .filter_map(|(game, game_key)| {
            let root = Path::new(&game.install_path);
            if !safe_text(&game.install_path) || !valid_media_path(root) || !root.is_absolute() {
                return None;
            }
            Some(json!({
                "gameKey": game_key,
                "root": root,
                "manifestName": "optiscaler_manifest.json",
                "backupDirectoryName": "OptiScalerBackup",
                "iniName": "OptiScaler.ini",
                "status": "pendingVerification"
            }))
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "versions": versions,
        "catalogsPendingValidation": catalogs,
        "componentCache": cache,
        "backupsPendingReconciliation": backups,
        "gameLocations": game_locations,
        "cacheSentinels": sentinels,
        "legacyRollbackJournalLocation": "OptiscalerClient/install-transactions"
    }))
}

#[derive(Eq, PartialEq)]
enum Observation {
    Content(Option<[u8; 32]>, u64),
    Directory(Option<Vec<OsString>>),
    File(bool),
}

impl Observation {
    fn kind(&self) -> u8 {
        match self {
            Self::Content(_, _) => 0,
            Self::Directory(_) => 1,
            Self::File(_) => 2,
        }
    }
}

pub(super) struct Source<'a> {
    root: &'a Path,
    observations: BTreeMap<(PathBuf, u8), Observation>,
    total_bytes: usize,
}

impl<'a> Source<'a> {
    fn new(root: &'a Path) -> Self {
        Self {
            root,
            observations: BTreeMap::new(),
            total_bytes: 0,
        }
    }

    fn absolute(&self, path: impl AsRef<Path>) -> PathBuf {
        let path = path.as_ref();
        if path.is_absolute() {
            path.to_owned()
        } else {
            self.root.join(path)
        }
    }

    fn observe(&mut self, path: PathBuf, value: Observation) -> Result<(), ProfileError> {
        let key = (path, value.kind());
        if let Some(previous) = self.observations.get(&key) {
            let same = match (previous, &value) {
                (Observation::Content(previous, _), Observation::Content(value, _)) => {
                    previous == value
                }
                _ => previous == &value,
            };
            return if same {
                Ok(())
            } else {
                Err(ProfileError::SourceChanged)
            };
        }
        if self.observations.len() >= ENTRY_LIMIT {
            return Err(ProfileError::TooLarge);
        }
        self.observations.insert(key, value);
        Ok(())
    }

    fn read(
        &mut self,
        path: impl AsRef<Path>,
        limit: u64,
    ) -> Result<Option<Vec<u8>>, ProfileError> {
        let path = self.absolute(path);
        let bytes = read_bytes(&path, limit)?;
        self.total_bytes += bytes.as_ref().map_or(0, Vec::len);
        if self.total_bytes > TOTAL_LIMIT {
            return Err(ProfileError::TooLarge);
        }
        let content = bytes.as_ref().map(|bytes| Sha256::digest(bytes).into());
        self.observe(path, Observation::Content(content, limit))?;
        Ok(bytes)
    }

    fn object(&mut self, path: impl AsRef<Path>) -> Result<Option<Object>, ProfileError> {
        self.read(path, JSON_LIMIT)?
            .map(|bytes| {
                let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
                let UniqueValue(json) = serde_json::from_slice(bytes).map_err(|error| {
                    if error.is_data() {
                        ProfileError::InvalidRecord
                    } else {
                        ProfileError::InvalidJson
                    }
                })?;
                let Value::Object(object) = json else {
                    return Err(ProfileError::InvalidRecord);
                };
                for field in ["schemaVersion", "SchemaVersion"] {
                    if let Some(value) = object.get(field) {
                        return Err(if value.as_u64().is_some_and(|version| version >= 1) {
                            ProfileError::FutureVersion
                        } else {
                            ProfileError::InvalidRecord
                        });
                    }
                }
                Ok(object)
            })
            .transpose()
    }

    fn list(&mut self, path: impl AsRef<Path>) -> Result<Vec<PathBuf>, ProfileError> {
        let path = self.absolute(path);
        let listed = list_names(&path)?;
        let result = listed
            .iter()
            .flatten()
            .map(|name| path.join(name))
            .collect();
        self.observe(path, Observation::Directory(listed))?;
        Ok(result)
    }

    fn is_file(&mut self, path: impl AsRef<Path>) -> Result<bool, ProfileError> {
        let path = self.absolute(path);
        let exists = checked_metadata(&path)?.is_some_and(|metadata| metadata.is_file());
        self.observe(path, Observation::File(exists))?;
        Ok(exists)
    }

    pub(super) fn verify(&self) -> Result<(), ProfileError> {
        for ((path, _), original) in &self.observations {
            let result = match original {
                Observation::Content(_, limit) => read_bytes(path, *limit).map(|bytes| {
                    Observation::Content(bytes.map(|bytes| Sha256::digest(bytes).into()), *limit)
                }),
                Observation::Directory(_) => list_names(path).map(Observation::Directory),
                Observation::File(_) => checked_metadata(path).map(|metadata| {
                    Observation::File(metadata.is_some_and(|metadata| metadata.is_file()))
                }),
            };
            if result.as_ref().ok() != Some(original) {
                return Err(ProfileError::SourceChanged);
            }
        }
        Ok(())
    }
}

fn list_names(path: &Path) -> Result<Option<Vec<OsString>>, ProfileError> {
    let Some(metadata) = checked_metadata(path)? else {
        return Ok(None);
    };
    if !metadata.is_dir() {
        return Err(ProfileError::InvalidSource);
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(path).map_err(io_error)? {
        if names.len() == ENTRY_LIMIT {
            return Err(ProfileError::TooLarge);
        }
        names.push(entry.map_err(io_error)?.file_name());
    }
    names.sort_unstable();
    Ok(Some(names))
}

struct UniqueValue(Value);

impl<'de> Deserialize<'de> for UniqueValue {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct UniqueVisitor;

        impl<'de> de::Visitor<'de> for UniqueVisitor {
            type Value = UniqueValue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("JSON with unique object fields")
            }

            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
                Ok(UniqueValue(value.into()))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                Ok(UniqueValue(value.into()))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                Ok(UniqueValue(value.into()))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
                Ok(UniqueValue(value.into()))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(UniqueValue(value.into()))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(UniqueValue(value.into()))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(UniqueValue(Value::Null))
            }

            fn visit_seq<A: de::SeqAccess<'de>>(
                self,
                mut sequence: A,
            ) -> Result<Self::Value, A::Error> {
                let mut values = Vec::new();
                while let Some(UniqueValue(value)) = sequence.next_element()? {
                    if values.len() == ENTRY_LIMIT {
                        return Err(de::Error::custom("too many elements"));
                    }
                    values.push(value);
                }
                Ok(UniqueValue(Value::Array(values)))
            }

            fn visit_map<A: de::MapAccess<'de>>(
                self,
                mut entries: A,
            ) -> Result<Self::Value, A::Error> {
                let mut object = Object::new();
                while let Some((key, UniqueValue(value))) = entries.next_entry()? {
                    if object.len() == ENTRY_LIMIT {
                        return Err(de::Error::custom("too many fields"));
                    }
                    if object.insert(key, value).is_some() {
                        return Err(de::Error::custom("duplicate JSON field"));
                    }
                }
                Ok(UniqueValue(Value::Object(object)))
            }
        }

        deserializer.deserialize_any(UniqueVisitor)
    }
}

fn read_bytes(path: &Path, limit: u64) -> Result<Option<Vec<u8>>, ProfileError> {
    if checked_metadata(path)?.is_none() {
        return Ok(None);
    }
    let file = open_regular(path).map_err(|error| match error.code {
        ErrorCode::InvalidSource => ProfileError::InvalidSource,
        ErrorCode::NotFound => ProfileError::SourceChanged,
        ErrorCode::AccessDenied => ProfileError::AccessDenied,
        _ => ProfileError::Unavailable,
    })?;
    if file.metadata().map_err(io_error)?.len() > limit {
        return Err(ProfileError::TooLarge);
    }
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(io_error)?;
    if bytes.len() as u64 > limit {
        return Err(ProfileError::TooLarge);
    }
    Ok(Some(bytes))
}

fn checked_metadata(path: &Path) -> Result<Option<Metadata>, ProfileError> {
    if !path.is_absolute() {
        return Err(ProfileError::InvalidSource);
    }
    let mut result = None;
    for ancestor in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
        // Windows UNC share prefix alone is not an openable directory.
        if !ancestor.has_root() || ancestor.components().count() == 1 && cfg!(windows) {
            continue;
        }
        let Some(item) = metadata(ancestor)? else {
            return Ok(None);
        };
        if is_link(&item) || (ancestor != path && !item.is_dir()) {
            return Err(ProfileError::InvalidSource);
        }
        result = Some(item);
    }
    Ok(result)
}

fn metadata(path: &Path) -> Result<Option<Metadata>, ProfileError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(error)),
    }
}

fn is_link(metadata: &Metadata) -> bool {
    if metadata.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x0400;
        metadata.file_attributes() & REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    false
}

fn io_error(error: std::io::Error) -> ProfileError {
    match error.kind() {
        ErrorKind::PermissionDenied => ProfileError::AccessDenied,
        _ => ProfileError::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use crate::library::LibrarySource;

    use super::*;

    use vault::UnavailableStore;

    fn put(root: &Path, name: &str, content: impl AsRef<[u8]>) {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn output(root: &Path, name: &str) -> Value {
        super::super::storage::read_json(&root.join(name)).unwrap()
    }

    #[test]
    fn conversion_preserves_choices_and_history_without_promoting_secrets() {
        let source = tempfile::tempdir().unwrap();
        let staging = tempfile::tempdir().unwrap();
        let origin = fs::canonicalize(source.path()).unwrap();
        let staging = fs::canonicalize(staging.path()).unwrap();
        let config = br#"{
            "Language":"pt-BR", "DefaultProfileName":"My preset",
            "DefaultOptiScalerChannel":"nightly", "DefaultOutputUpscalerBackend":3,
            "SteamGridDBApiKey":"fixture-secret-value",
            "FutureUnknown":{"Value":"fixture-unknown-value"},
            "Network":{"ProxyHost":"https://fixture-user:fixture-pass@example.invalid","ProxyRequiresAuth":true}
        }"#;
        put(&origin, "config.json", config);
        put(
            &origin,
            "Profiles/builtin/Default.json",
            br#"{"Name":"Default","IniSettings":{"OptiScaler":{"OverlayMenu":"auto"}}}"#,
        );
        put(
            &origin,
            "Profiles/custom/Custom.json",
            br#"{"Name":"My preset","IniSettings":{"Extra":{"Key":"auto"}}}"#,
        );
        let ini = b"; user comment\r\n[Extra]\r\nKey=auto\r\n";
        put(&origin, "Profiles/custom/Custom.ini", ini);
        let image = b"BM\x3a\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0\x01\0\0\0\x01\0\0\0\x01\0\x18\0\0\0\0\0\x04\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x11\x22\x33\0";
        put(&origin, "chosen.png", image);
        put(
            &origin,
            "OptiScaler.ini",
            b"; ProxyPassword=fixture-pass\n[Extra]\nKey=auto\n",
        );
        assert_eq!(image_type(b"\x89PNG\r\n\x1a\n"), None);
        put(&origin, "Covers/Manual_test.nocover", b"");
        put(&origin, "Cache/Fakenvapi/nvapi64.dll", b"inert");
        put(&origin, "Backups/removed-game/manifest.json", b"{}");
        put(
            &origin,
            "versions.json",
            br#"{"FakenvapiVersion":"default"}"#,
        );
        put(&origin, "games.json", br#"[{"Name":"Fixture","AppId":"Manual_test","Platform":8,"CoverImageUrl":"chosen.png","IconImagePath":"https://fixture-user:fixture-pass@example.invalid/icon.png"}]"#);
        let games = LibrarySource::new(Some(origin.join("games.json")))
            .load()
            .unwrap()
            .games;
        let game_key = Uuid::new_v4();
        let (summary, _) = collect_with_store(
            &origin,
            &staging,
            &staging,
            &games,
            &[game_key],
            "fixture-profile",
            &UnavailableStore,
        )
        .unwrap();
        assert_eq!((summary.games, summary.profiles, summary.media), (1, 2, 1));
        assert_eq!(summary.pending_credentials, 2);

        let settings = output(&staging, "settings.json");
        assert_eq!(settings["preferences"]["Language"], "pt-BR");
        assert_eq!(
            settings["preferences"]["DefaultOutputUpscalerBackend"],
            "xeSS"
        );
        assert!(
            settings["preferences"]["Network"]
                .get("ProxyHost")
                .is_none()
        );
        let profiles = output(&staging, "profiles.json");
        assert_eq!(profiles["iniTemplates"], json!({}));
        assert_eq!(profiles["entries"][0]["name"], DEFAULT_PROFILE);
        assert_eq!(profiles["default"], profiles["entries"][1]["id"]);
        assert_eq!(profiles["entries"][1]["overrides"]["Extra"]["Key"], "auto");
        assert_eq!(
            fs::read(staging.join(profiles["entries"][1]["ini"].as_str().unwrap())).unwrap(),
            ini
        );
        let media = output(&staging, "media.json");
        assert_eq!(media["entries"][0]["gameKey"], game_key.to_string());
        assert_eq!(
            fs::read(staging.join(media["entries"][0]["location"].as_str().unwrap())).unwrap(),
            image
        );
        assert!(media["entries"][1]["location"].is_null());
        let history = output(&staging, "historical.json");
        assert_eq!(
            history["references"]["componentCache"][0]["label"],
            "default"
        );
        assert_eq!(
            history["references"]["cacheSentinels"][0],
            "Covers/Manual_test.nocover"
        );
        assert!(history["references"]["backupsPendingReconciliation"][0]["manifest"].is_string());
        for entry in fs::read_dir(&staging).unwrap() {
            let bytes = fs::read(entry.unwrap().path()).unwrap();
            let text = String::from_utf8_lossy(&bytes);
            for forbidden in [
                "fixture-secret",
                "fixture-unknown",
                "fixture-user",
                "fixture-pass",
            ] {
                assert!(!text.contains(forbidden));
            }
        }
        assert_eq!(fs::read(origin.join("config.json")).unwrap(), config);
        assert_eq!(fs::read(origin.join("chosen.png")).unwrap(), image);

        let (repeated, _) = collect_with_store(
            &origin,
            &staging,
            &staging,
            &games,
            &[game_key],
            "fixture-profile",
            &UnavailableStore,
        )
        .unwrap();
        assert_eq!(repeated.media, summary.media);
        assert_eq!(output(&staging, "media.json"), media);
    }

    #[test]
    fn observation_distinguishes_malformed_future_and_changed_source() {
        let source = tempfile::tempdir().unwrap();
        let origin = fs::canonicalize(source.path()).unwrap();
        let mut observation = Source::new(&origin);
        put(&origin, "truncated.json", b"{\"Language\":");
        assert_eq!(
            observation.object("truncated.json"),
            Err(ProfileError::InvalidJson)
        );
        put(
            &origin,
            "duplicate.json",
            br#"{"Network":{"ProxyHost":"first","ProxyHost":"second"}}"#,
        );
        assert_eq!(
            observation.object("duplicate.json"),
            Err(ProfileError::InvalidRecord)
        );
        put(
            &origin,
            "future.json",
            br#"{"SchemaVersion":8,"Unknown":"retained"}"#,
        );
        assert_eq!(
            observation.object("future.json"),
            Err(ProfileError::FutureVersion)
        );
        put(&origin, "missing.json", b"{}");
        assert!(observation.verify().is_ok());
        put(&origin, "truncated.json", b"{}");
        assert_eq!(observation.verify(), Err(ProfileError::SourceChanged));
    }

    #[test]
    fn media_policy_keeps_local_names_and_discards_credential_urls() {
        for value in [
            r"C:\Users\Player\cover.png",
            "/home/player/cover.png",
            "portable/cover.png",
            "HTTPS://example.invalid/assets/cover.png",
        ] {
            assert!(safe_media_reference(value), "{value}");
        }
        for value in [
            "https://user:pass@example.invalid/cover.png",
            "https://example.invalid/cover.png?access_token=opaque",
            "https://example.invalid/cover.png#fragment",
            "data:image/png;base64,opaque",
            "../private.png",
        ] {
            assert!(!safe_media_reference(value), "{value}");
        }
    }
}
