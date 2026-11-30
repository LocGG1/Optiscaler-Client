use std::{
    fs::{self, File, Metadata, OpenOptions},
    path::Path,
};

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::library::{ErrorCode, Game, LibraryError, Platform};

pub(crate) fn open_regular(path: &Path) -> Result<File, LibraryError> {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        if !matches!(
            path.components().next(),
            Some(Component::Prefix(prefix))
                if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)
                    | Prefix::UNC(_, _) | Prefix::VerbatimUNC(_, _))
        ) {
            return Err(ErrorCode::InvalidSource.into());
        }
    }

    ensure_regular(&fs::symlink_metadata(path)?)?;
    let mut options = OpenOptions::new();
    options.read(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }

    let file = options.open(path)?;
    ensure_regular(&file.metadata()?)?;
    Ok(file)
}

pub(crate) fn ensure_regular(metadata: &Metadata) -> Result<(), LibraryError> {
    if !metadata.is_file() {
        return Err(ErrorCode::InvalidSource.into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(ErrorCode::InvalidSource.into());
        }
    }
    Ok(())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::{fs, os::fd::AsRawFd};

    use super::open_regular;

    #[test]
    fn opens_regular_file_without_following_links_or_blocking() {
        let fixture = tempfile::NamedTempFile::new().unwrap();

        // Check the descriptor flags to exercise the protection between stat and open.
        let file = open_regular(fixture.path()).unwrap();
        let fdinfo = fs::read_to_string(format!("/proc/self/fdinfo/{}", file.as_raw_fd())).unwrap();
        let flags = fdinfo
            .lines()
            .find_map(|line| line.strip_prefix("flags:"))
            .expect("fdinfo must report the open flags");
        let flags = i32::from_str_radix(flags.trim(), 8).unwrap();
        assert_eq!(flags & libc::O_NONBLOCK, libc::O_NONBLOCK);
        assert_eq!(flags & libc::O_NOFOLLOW, libc::O_NOFOLLOW);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(crate) struct HistoricalGame {
    #[serde(default)]
    pub app_id: String,
    name: String,
    #[serde(default)]
    platform: i32,
    #[serde(default)]
    install_path: String,
    #[serde(default)]
    executable_path: String,
    cover_image_url: Option<String>,
    icon_image_path: Option<String>,
    #[serde(default)]
    is_hidden: bool,
    #[serde(default)]
    is_favorite: bool,
    #[serde(default)]
    display_order: i32,
    #[serde(default, deserialize_with = "optional_object")]
    frame_generation_settings: Option<FrameGenerationSettings>,
    #[serde(default, deserialize_with = "optional_object")]
    upscaling_quality_settings: Option<UpscalingQualitySettings>,
    #[serde(default, deserialize_with = "optional_object")]
    output_upscaler_settings: Option<OutputUpscalerSettings>,
    #[serde(default)]
    is_optiscaler_installed: bool,
}

pub(crate) fn decode_object<T: serde::de::DeserializeOwned>(
    raw: &RawValue,
) -> serde_json::Result<T> {
    if !raw.get().starts_with('{') {
        return Err(serde::de::Error::custom("expected an object"));
    }
    serde_json::from_str(raw.get())
}

fn optional_object<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let raw = Option::<&RawValue>::deserialize(deserializer)?;
    raw.map(decode_object)
        .transpose()
        .map_err(serde::de::Error::custom)
}

impl HistoricalGame {
    pub fn platform(&self) -> Platform {
        match self.platform {
            0 => Platform::Steam,
            1 => Platform::Epic,
            2 => Platform::Gog,
            3 => Platform::Xbox,
            4 => Platform::Ea,
            5 => Platform::BattleNet,
            6 => Platform::Ubisoft,
            7 if self.app_id.starts_with("Manual_") => Platform::Manual,
            7 => Platform::Lutris,
            8 => Platform::Manual,
            9 => Platform::Custom,
            _ => Platform::Unknown,
        }
    }

    pub fn into_game(self, platform: Platform) -> Game {
        Game {
            id: self.app_id,
            name: self.name,
            platform,
            legacy_platform: self.platform,
            install_path: self.install_path,
            executable_path: self.executable_path,
            cover_image_url: self.cover_image_url,
            icon_image_path: self.icon_image_path,
            is_hidden: self.is_hidden,
            is_favorite: self.is_favorite,
            display_order: self.display_order,
            frame_generation_settings: self.frame_generation_settings,
            upscaling_quality_settings: self.upscaling_quality_settings,
            output_upscaler_settings: self.output_upscaler_settings,
            historical_optiscaler_installed: self.is_optiscaler_installed,
        }
    }
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(
    default,
    rename_all(serialize = "camelCase", deserialize = "PascalCase")
)]
pub struct FrameGenerationSettings {
    #[serde(alias = "route")]
    route: i32,
    #[serde(alias = "output")]
    output: i32,
    #[serde(alias = "multiFrameMode")]
    multi_frame_mode: i32,
    #[serde(alias = "advancedMode")]
    advanced_mode: bool,
    #[serde(alias = "dynamicTargetFps")]
    dynamic_target_fps: Option<f64>,
    #[serde(alias = "appliedAtUtc")]
    applied_at_utc: Option<String>,
    #[serde(alias = "nvngxReplacement")]
    nvngx_replacement: i32,
    #[serde(alias = "dlssEnablerVersion")]
    dlss_enabler_version: Option<String>,
    #[serde(alias = "streamlineVersion")]
    streamline_version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(
    default,
    rename_all(serialize = "camelCase", deserialize = "PascalCase")
)]
pub struct UpscalingQualitySettings {
    #[serde(alias = "preset")]
    preset: i32,
    #[serde(alias = "customRatio")]
    custom_ratio: f64,
    #[serde(alias = "appliedAtUtc")]
    applied_at_utc: Option<String>,
}

impl Default for UpscalingQualitySettings {
    fn default() -> Self {
        Self {
            preset: 0,
            custom_ratio: 1.5,
            applied_at_utc: None,
        }
    }
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(
    default,
    rename_all(serialize = "camelCase", deserialize = "PascalCase")
)]
pub struct OutputUpscalerSettings {
    #[serde(alias = "backend")]
    backend: i32,
    #[serde(alias = "appliedAtUtc")]
    applied_at_utc: Option<String>,
}
