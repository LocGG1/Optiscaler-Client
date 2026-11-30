#[cfg(feature = "desktop")]
macro_rules! library_commands {
    ($($command:ident),+ $(,)?) => {
        const COMMANDS: &[&str] = &[$(stringify!($command)),+];
    };
}

#[cfg(feature = "desktop")]
include!("src/commands.in");

fn main() {
    #[cfg(feature = "desktop")]
    {
        println!("cargo:rerun-if-changed=src/commands.in");
        let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
        tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
            .expect("invalid desktop permissions or configuration");
    }
}
