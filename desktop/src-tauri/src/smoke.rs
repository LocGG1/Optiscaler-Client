//! End-to-end probe, compiled only with the explicit webview-smoke feature.
use std::{
    io,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use tauri::{App, Manager, Url, WebviewUrl, WebviewWindowBuilder};

const NAVIGATION_PROBE: &str = "https://example.invalid/";
const SCRIPT: &str = include_str!("../tests/webview.js");
const SNAPSHOT: &str = include_str!("../tests/fixtures/snapshot.json");
const ERRORS: &str = include_str!("../tests/fixtures/errors.json");

pub(super) fn native_scenario() -> bool {
    std::env::args_os()
        .nth(3)
        .is_some_and(|scenario| matches!(scenario.to_str(), Some("nativeImport" | "nativeReopen")))
}

#[derive(Default)]
struct Reports {
    main: bool,
    other: bool,
}

pub(super) fn build_windows<'a>(
    app: &'a App,
    main: WebviewWindowBuilder<'a, tauri::Wry, App>,
    dev_url: Option<Url>,
) -> Result<(), Box<dyn std::error::Error>> {
    let args = || std::env::args_os();
    let profile = args()
        .nth(2)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() && path.is_dir())
        .ok_or_else(|| io::Error::other("Provide a disposable WebView profile directory."))?;
    let scenario = args()
        .nth(3)
        .and_then(|value| value.into_string().ok())
        .ok_or_else(|| io::Error::other("Provide a smoke scenario."))?;
    let config = serde_json::to_string(&(&scenario, SNAPSHOT, ERRORS, NAVIGATION_PROBE))?;
    let main_script = format!("const smokeConfig = {config};\n{SCRIPT}");

    let reports = Arc::new(Mutex::new(Reports::default()));
    let blocked_navigation = Arc::new(AtomicBool::new(false));
    let blocked_from_navigation = blocked_navigation.clone();
    let blocked_from_report = blocked_navigation.clone();
    let main_reports = reports.clone();
    let needs_navigation_probe = scenario == "populated";
    main.data_directory(profile.join("main"))
        .on_navigation(move |url| {
            let allowed = super::local_navigation(url, dev_url.as_ref());
            if !allowed && url.as_str() == NAVIGATION_PROBE {
                blocked_from_navigation.store(true, Ordering::Relaxed);
            }
            allowed
        })
        .on_document_title_changed(move |window, title| {
            let Some(result) = title.strip_prefix("Smoke: ") else {
                return;
            };
            if result != "ok" {
                eprintln!("Main webview: {result}");
                window.app_handle().exit(1);
                return;
            }
            if needs_navigation_probe && !blocked_from_report.load(Ordering::Relaxed) {
                eprintln!("Main webview: external navigation was not verified");
                window.app_handle().exit(1);
                return;
            }
            let done = {
                let mut reports = main_reports.lock().unwrap();
                reports.main = true;
                reports.other
            };
            if done {
                window.app_handle().exit(0);
            }
        })
        .initialization_script(main_script)
        .build()?;

    WebviewWindowBuilder::new(app, "without-access", WebviewUrl::App("index.html".into()))
        .data_directory(profile.join("denied"))
        .visible(false)
        .on_document_title_changed(move |window, title| {
            let Some(result) = title.strip_prefix("Smoke: ") else {
                return;
            };
            if result != "ok" {
                eprintln!("Unprivileged webview: {result}");
                window.app_handle().exit(1);
                return;
            }
            let done = {
                let mut reports = reports.lock().unwrap();
                reports.other = true;
                reports.main
            };
            if done {
                window.app_handle().exit(0);
            }
        })
        .initialization_script(format!("const smokeConfig = null;\n{SCRIPT}"))
        .build()?;

    Ok(())
}
