use crate::state::{blocking, CmdResult};
use deck_engine::context;
use deck_engine::icons;
use deck_engine::system::Setting;
use serde::Serialize;

#[derive(Serialize)]
pub struct Glyph {
    id: &'static str,
    label: &'static str,
}

#[tauri::command]
pub fn glyphs() -> Vec<Glyph> {
    icons::GLYPHS.iter().map(|(id, label, _)| Glyph { id, label }).collect()
}

#[derive(Serialize)]
pub struct RunningApp {
    exe: String,
    title: String,
    path: String,
}

#[tauri::command]
pub async fn running_apps() -> Vec<RunningApp> {
    context::visible_apps()
        .into_iter()
        .map(|app| RunningApp { exe: app.exe, title: app.title, path: app.path })
        .collect()
}

#[tauri::command]
pub async fn audio_devices(setting: Setting) -> CmdResult<Vec<String>> {
    blocking(move || deck_engine::system::audio_devices(setting)).await
}
