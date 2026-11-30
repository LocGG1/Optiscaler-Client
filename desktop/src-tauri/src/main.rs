#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::{path::PathBuf, process::ExitCode};

use optiscaler_desktop::library::{ErrorCode, LibraryError, LibrarySnapshot, LibrarySource};
use tauri::{State, Url, WebviewWindowBuilder, webview::NewWindowResponse};

#[cfg(feature = "webview-smoke")]
mod smoke;

#[tauri::command]
async fn get_library(source: State<'_, LibrarySource>) -> Result<LibrarySnapshot, LibraryError> {
    let app_source = source.inner().clone();
    tauri::async_runtime::spawn_blocking(move || app_source.load())
        .await
        .map_err(|_| LibraryError::from(ErrorCode::Unavailable))?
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
        .manage(LibrarySource::new(source))
        .setup(|app| {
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
