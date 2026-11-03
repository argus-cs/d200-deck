use std::sync::mpsc::channel;
use crate::state::{blocking, engine_answer, AddonJob, CmdResult, DeckState};
use deck_engine::addons::{self, catalog, Choice, Settings};
use deck_engine::runtime::Command;
use deck_engine::icons;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub async fn addon_options(state: State<'_, DeckState>, addon: String, action: String, field: String, settings: Settings) -> CmdResult<Vec<Choice>> {
    let addons = engine(&state)?.addons();
    blocking(move || addons.options(&addon, &action, &field, &settings)).await
}

#[tauri::command]
pub async fn addon_icon(state: State<'_, DeckState>, addon: String, icon: String) -> CmdResult<String> {
    if icons::is_glyph(&icon) {
        return Ok(icon);
    }
    let addons = engine(&state)?.addons();
    blocking(move || {
        let source = addons.image(&addon, &icon)?;
        let extension = if icons::is_svg(&icon) { "svg" } else { "png" };
        let stem = source.file_stem().unwrap_or_default().to_string_lossy().to_string();
        store_addon_icon(&format!("addon-{stem}"), extension, |target| std::fs::copy(&source, target).map(|_| ()))
    })
    .await
}

#[tauri::command]
pub fn rescan_addons(state: State<DeckState>) {
    state.send(Command::RescanAddons);
}

#[tauri::command]
pub fn retry_addon(state: State<DeckState>, id: String) {
    state.send(Command::RetryAddon(id));
}

#[tauri::command]
pub async fn addon_catalog(refresh: bool) -> CmdResult<catalog::Listing> {
    blocking(move || catalog::list(&config_dir(), refresh)).await
}

#[tauri::command]
pub async fn install_addon(state: State<'_, DeckState>, id: String) -> CmdResult<()> {
    let Some(_job) = AddonJob::start(&state, &id) else {
        return Ok(());
    };
    let engine = engine(&state)?;
    let staged = blocking(move || catalog::fetch(&config_dir(), &addons::staging(&config_dir()), &id)).await?;
    let (reply, answer) = channel();
    engine.send(Command::InstallAddon(staged, reply));
    blocking(move || engine_answer(answer)).await
}

#[tauri::command]
pub async fn remove_addon(state: State<'_, DeckState>, folder: String) -> CmdResult<()> {
    let Some(_job) = AddonJob::start(&state, &folder) else {
        return Ok(());
    };
    let (reply, answer) = channel();
    engine(&state)?.send(Command::RemoveAddon(folder, reply));
    blocking(move || engine_answer(answer)).await
}

#[tauri::command]
pub async fn open_addon_page(id: String) -> CmdResult<()> {
    let entry = blocking(move || catalog::find(&config_dir(), &id)).await?;
    match entry.homepage {
        Some(page) if page.starts_with("https://") => open(page, None),
        _ => Err(anyhow::anyhow!("o {} não tem uma página", entry.name).into()),
    }
}

#[tauri::command]
pub async fn open_addons_folder() -> CmdResult<()> {
    let folder = addons::folder(&config_dir());
    std::fs::create_dir_all(&folder)?;
    open(folder.display().to_string(), None)
}

#[tauri::command]
pub async fn open_addons_guide() -> CmdResult<()> {
    open("https://github.com/argus-cs/d200-deck/blob/main/docs/addons.md".into(), None)
}

#[tauri::command]
pub async fn open_log() -> CmdResult<()> {
    open(deck_engine::logging::file(&config_dir()).display().to_string(), None)
}

#[tauri::command]
pub fn extension_folder(app: AppHandle) -> CmdResult<String> {
    Ok(app.path().resource_dir()?.join("extension-edge").display().to_string())
}

#[tauri::command]
pub async fn open_extension_folder(app: AppHandle) -> CmdResult<()> {
    open(extension_folder(app)?, None)
}

#[tauri::command]
pub async fn open_edge_extensions() -> CmdResult<()> {
    open("msedge.exe".into(), Some("edge://extensions".into()))
}

fn engine(state: &DeckState) -> anyhow::Result<&deck_engine::runtime::Engine> {
    state.engine.get().ok_or_else(|| anyhow::anyhow!("o motor ainda não iniciou"))
}

fn open(target: String, args: Option<String>) -> CmdResult<()> {
    Ok(deck_engine::actions::execute(&deck_engine::config::Action::Open { target, args, watch: false })?)
}

fn store_addon_icon(stem: &str, extension: &str, write: impl FnOnce(&std::path::Path) -> std::io::Result<()>) -> anyhow::Result<String> {
    let folder = config_dir().join("icons");
    std::fs::create_dir_all(&folder)?;
    let target = folder.join(format!("{stem}.{extension}"));
    write(&target)?;
    Ok(format!("icons/{}", target.file_name().unwrap_or_default().to_string_lossy()))
}

fn config_dir() -> std::path::PathBuf {
    deck_engine::config::Config::dir_of(&deck_engine::config::Config::default_path())
}
