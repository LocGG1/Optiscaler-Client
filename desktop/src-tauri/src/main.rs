#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
};

use optiscaler_desktop::{
    library::{ErrorCode, LibraryError, LibrarySnapshot, LibrarySource},
    profile::{LibraryChange, NativeSnapshot, ProfileError, ProfileStore},
};
use serde::Serialize;
use tauri::{Manager, State, Url, WebviewWindow, WebviewWindowBuilder, webview::NewWindowResponse};

#[cfg(feature = "webview-smoke")]
mod smoke;

#[tauri::command]
async fn get_library(source: State<'_, LibrarySource>) -> Result<LibrarySnapshot, LibraryError> {
    let app_source = source.inner().clone();
    tauri::async_runtime::spawn_blocking(move || app_source.load())
        .await
        .map_err(|_| LibraryError::from(ErrorCode::Unavailable))?
}

enum Session {
    Preview,
    Native(Arc<ProfileStore>),
    Unavailable,
}

impl Session {
    fn native(&self) -> Result<Arc<ProfileStore>, ProfileError> {
        match self {
            Self::Native(store) => Ok(store.clone()),
            Self::Preview => Err(ProfileError::ProfileMissing),
            Self::Unavailable => Err(ProfileError::Unavailable),
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ProfileStatus {
    Preview,
    NeedsImport,
    Ready { profile: NativeSnapshot },
}

#[tauri::command]
async fn get_profile(session: State<'_, Session>) -> Result<ProfileStatus, ProfileError> {
    if matches!(session.inner(), Session::Preview) {
        return Ok(ProfileStatus::Preview);
    }
    let store = session.native()?;
    tauri::async_runtime::spawn_blocking(move || {
        Ok(match store.snapshot()? {
            Some(profile) => ProfileStatus::Ready { profile },
            None => ProfileStatus::NeedsImport,
        })
    })
    .await
    .map_err(|_| ProfileError::Unavailable)?
}

#[tauri::command]
async fn import_profile(
    session: State<'_, Session>,
    window: WebviewWindow,
    choose_source: bool,
) -> Result<Option<NativeSnapshot>, ProfileError> {
    let store = session.native()?;
    let source = if choose_source {
        let Some(path) = rfd::AsyncFileDialog::new()
            .set_parent(&window)
            .pick_folder()
            .await
            .map(|file| file.path().to_owned())
        else {
            return Ok(None);
        };
        Some(path)
    } else {
        None
    };
    tauri::async_runtime::spawn_blocking(move || store.import(source.as_deref()).map(Some))
        .await
        .map_err(|_| ProfileError::Unavailable)?
}

#[tauri::command]
async fn change_library(
    session: State<'_, Session>,
    window: WebviewWindow,
    revision: String,
    change: LibraryChange,
) -> Result<Option<NativeSnapshot>, ProfileError> {
    let store = session.native()?;
    let executable = if matches!(change, LibraryChange::Add { .. }) {
        let Some(path) = pick_executable(&window).await else {
            return Ok(None);
        };
        Some(path)
    } else {
        None
    };
    tauri::async_runtime::spawn_blocking(move || {
        store.change(&revision, change, executable).map(Some)
    })
    .await
    .map_err(|_| ProfileError::Unavailable)?
}

async fn pick_executable(window: &WebviewWindow) -> Option<PathBuf> {
    #[cfg(feature = "webview-smoke")]
    if smoke::native_scenario() {
        return std::env::args_os().nth(5).map(PathBuf::from);
    }
    rfd::AsyncFileDialog::new()
        .set_parent(window)
        .add_filter(".exe", &["exe"])
        .pick_file()
        .await
        .map(|file| file.path().to_owned())
}

fn app_session(app: &tauri::App, preview_path: Option<&Path>) -> Session {
    #[cfg(feature = "webview-smoke")]
    if smoke::native_scenario() {
        return match (
            std::env::args_os().nth(4),
            preview_path.and_then(Path::parent),
        ) {
            (Some(root), Some(legacy)) => Session::Native(Arc::new(ProfileStore::new(
                PathBuf::from(root),
                legacy.to_owned(),
            ))),
            _ => Session::Unavailable,
        };
    }

    if preview_path.is_some() {
        return Session::Preview;
    }
    let Ok(config) = app.path().config_dir() else {
        return Session::Unavailable;
    };
    let legacy = std::env::var_os("OPTISCALER_CLIENT_APPDATA")
        .filter(|value| !value.to_string_lossy().trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| config.join("OptiscalerClient"));
    Session::Native(Arc::new(ProfileStore::new(
        config.join("OptiScalerClientRust"),
        legacy,
    )))
}

macro_rules! library_commands {
    ($($command:ident),+ $(,)?) => {
        fn desktop_builder() -> tauri::Builder<tauri::Wry> {
            tauri::Builder::default().invoke_handler(tauri::generate_handler![$($command),+])
        }
    };
}

include!("commands.in");

fn local_navigation(url: &Url, dev_url: Option<&Url>) -> bool {
    if !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    if let Some(dev_url) = dev_url {
        return url.origin() == dev_url.origin();
    }
    let origin = (url.scheme(), url.host_str(), url.port());
    #[cfg(windows)]
    return origin == ("http", Some("tauri.localhost"), None);
    #[cfg(not(windows))]
    return origin == ("tauri", Some("localhost"), None);
}

fn main() -> ExitCode {
    let source = std::env::args_os().nth(1).map(PathBuf::from);
    let result = desktop_builder()
        .manage(LibrarySource::new(source.clone()))
        .setup(move |app| {
            app.manage(app_session(app, source.as_deref()));
            let config = &app.config().app.windows[0];
            let dev_url = if cfg!(feature = "custom-protocol") {
                None
            } else {
                app.config().build.dev_url.clone()
            };
            let window = WebviewWindowBuilder::from_config(app, config)?
                .on_new_window(|_, _| NewWindowResponse::Deny);
            #[cfg(feature = "webview-smoke")]
            {
                smoke::build_windows(app, window, dev_url)?;
            }
            #[cfg(not(feature = "webview-smoke"))]
            window
                .on_navigation(move |url| local_navigation(url, dev_url.as_ref()))
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!());

    if result.is_err() {
        eprintln!("Could not start OptiScaler Client.");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
