use deck_engine::addons;
use deck_engine::config::Config;
use crate::window::ADDON_FLAG;

/// Runs the addon named after `--addon`, if asked to, and returns its exit
/// code. No window, tray or single-instance check: the engine that started
/// it talks to it over stdin and stdout, and its stderr goes to the log.
pub fn run_addon() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    let at = args.iter().position(|arg| arg == ADDON_FLAG)?;
    Some(match args.get(at + 1).map(String::as_str) {
        Some("steam") => steam_addon::run(),
        other => {
            eprintln!("addon desconhecido: {other:?}");
            2
        }
    })
}

/// The Steam addon comes with the app and starts enabled where Steam is
/// installed, the first time the app meets it; after that the person decides.
/// Its data folder marks that the app already did (it exists once it ran).
pub fn enable_steam_addon() {
    let marker = addons::data_folder(&config_dir(), steam_addon::ID);
    if marker.exists() || !steam_addon::installed() {
        return;
    }
    let enabled = (|| -> anyhow::Result<()> {
        let path = Config::default_path();
        let mut config = Config::load_or_create(&path)?;
        if !config.addons.iter().any(|id| id == steam_addon::ID) {
            config.addons.push(steam_addon::ID.to_string());
            config.save(&path)?;
        }
        std::fs::create_dir_all(&marker)?;
        Ok(())
    })();
    match enabled {
        Ok(()) => log::info!("addon da Steam ligado: a Steam está instalada"),
        // A config with an error: the next start tries again.
        Err(e) => log::warn!("o addon da Steam não foi ligado: {e:#}"),
    }
}

pub fn config_dir() -> std::path::PathBuf {
    Config::dir_of(&Config::default_path())
}

/// `\\?\C:\…` (how Tauri hands the install folder) as `C:\…`, which reads
/// better where the window shows it. A network path keeps its prefix.
pub fn plain_path(path: std::path::PathBuf) -> std::path::PathBuf {
    match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(rest) if !rest.starts_with("UNC") => std::path::PathBuf::from(rest),
        _ => path,
    }
}

