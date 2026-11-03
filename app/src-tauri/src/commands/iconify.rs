use crate::state::{blocking, CmdResult};
use deck_engine::iconify;

#[tauri::command]
pub async fn iconify_sets() -> CmdResult<Vec<iconify::IconSet>> {
    blocking(|| iconify::sets(&config_dir())).await
}

#[tauri::command]
pub async fn iconify_icons(prefix: String, filter: String, offset: usize, limit: usize) -> CmdResult<iconify::Page> {
    blocking(move || iconify::icons(&config_dir(), &prefix, &filter, offset, limit)).await
}

#[tauri::command]
pub async fn iconify_search(query: String) -> CmdResult<Vec<iconify::Icon>> {
    blocking(move || iconify::search(&query)).await
}

#[tauri::command]
pub async fn iconify_samples(ids: Vec<String>) -> CmdResult<Vec<iconify::Icon>> {
    blocking(move || iconify::samples(&config_dir(), &ids)).await
}

#[tauri::command]
pub async fn iconify_save(id: String) -> CmdResult<String> {
    blocking(move || iconify::save(&config_dir(), &id)).await
}

fn config_dir() -> std::path::PathBuf {
    deck_engine::config::Config::dir_of(&deck_engine::config::Config::default_path())
}
