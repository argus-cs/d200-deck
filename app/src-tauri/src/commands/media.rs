use std::path::{Path, PathBuf};
use crate::state::{blocking, CmdResult, DeckState};
use deck_engine::config::{KeyFace, LabelStyle, Screen};
use deck_engine::icons;
use tauri::{State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

/// An icon on a background, as the icon picker shows it.
#[tauri::command]
pub async fn render_icon(icon: Option<String>, color: String, icon_color: Option<String>) -> CmdResult<String> {
    blocking(move || Ok(icons::data_url(&icons::render(icon.as_deref(), &color, icon_color.as_deref(), &config_dir())?))).await
}

/// A whole key as the device shows it: colors, frame and label.
#[tauri::command]
pub async fn render_key(key: KeyFace, label: LabelStyle) -> CmdResult<String> {
    blocking(move || {
        let default_text = icons::default_text_color(&label);
        let look = icons::Look::new(&key.appearance(), &label, &default_text, false);
        Ok(icons::data_url(&icons::render_key(&look, &config_dir())?))
    })
    .await
}

/// The visor with example data; `None` when the device draws it itself.
#[tauri::command]
pub async fn render_screen(screen: Screen) -> CmdResult<Option<String>> {
    blocking(move || Ok(deck_engine::screen::preview(&screen, &config_dir())?.map(|png| icons::data_url(&png)))).await
}

/// The icon of an app (its exe), saved for a key. Returns the path to store.
#[tauri::command]
pub async fn app_icon(path: String) -> CmdResult<String> {
    blocking(move || {
        let exe = PathBuf::from(&path);
        let png = icons::app_icon(&exe)?;
        let stem = exe.file_stem().unwrap_or_default().to_string_lossy().to_string();
        store_icon(&format!("app-{stem}"), "png", |target| std::fs::write(target, &png))
    })
    .await
}

/// Any file, for the "open" action: a program, a document, a shortcut.
#[tauri::command]
pub async fn pick_file(window: WebviewWindow) -> CmdResult<Option<String>> {
    Ok(pick(&window, None)?.map(|path| path.display().to_string()))
}

#[tauri::command]
pub async fn pick_app_icon(window: WebviewWindow) -> CmdResult<Option<String>> {
    match pick(&window, Some(("Programa", &["exe"])))? {
        None => Ok(None),
        Some(exe) => app_icon(exe.display().to_string()).await.map(Some),
    }
}

/// Lets the person pick a PNG and copies it into the config folder, so the
/// key keeps working if the original moves. Returns the path to store.
#[tauri::command]
pub async fn pick_image(window: WebviewWindow) -> CmdResult<Option<String>> {
    let Some(source) = pick(&window, Some(("Imagem PNG", &["png"])))? else {
        return Ok(None);
    };
    let stem = source.file_stem().unwrap_or_default().to_string_lossy().to_string();
    Ok(Some(store_icon(&stem, "png", |target| std::fs::copy(&source, target).map(|_| ()))?))
}

/// The icon Edge keeps for an open page, saved for a key.
#[tauri::command]
pub async fn site_icon(state: State<'_, DeckState>, url: String, host: String) -> CmdResult<String> {
    let browser = engine(&state)?.browser();
    blocking(move || {
        let png = icons::frame_bytes(&browser.favicon(&url)?)?;
        store_icon(&format!("site-{host}"), "png", |target| std::fs::write(target, &png))
    })
    .await
}

fn engine(state: &DeckState) -> anyhow::Result<&deck_engine::runtime::Engine> {
    state.engine.get().ok_or_else(|| anyhow::anyhow!("o motor ainda não iniciou"))
}

fn pick(window: &WebviewWindow, filter: Option<(&str, &[&str])>) -> anyhow::Result<Option<PathBuf>> {
    let mut dialog = window.dialog().file().set_parent(window);
    if let Some((name, extensions)) = filter {
        dialog = dialog.add_filter(name, extensions);
    }
    dialog.blocking_pick_file().map(|picked| picked.into_path()).transpose().map_err(Into::into)
}

fn store_icon(stem: &str, extension: &str, write: impl FnOnce(&Path) -> std::io::Result<()>) -> anyhow::Result<String> {
    let folder = config_dir().join("icons");
    std::fs::create_dir_all(&folder)?;
    let target = free_name(&folder, stem, extension);
    write(&target)?;
    Ok(format!("icons/{}", target.file_name().unwrap_or_default().to_string_lossy()))
}

fn free_name(folder: &Path, stem: &str, extension: &str) -> PathBuf {
    let stem: String = stem.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '.' { c } else { '-' }).collect();
    let mut candidate = folder.join(format!("{stem}.{extension}"));
    let mut n = 2;
    while candidate.exists() {
        candidate = folder.join(format!("{stem}-{n}.{extension}"));
        n += 1;
    }
    candidate
}

fn config_dir() -> PathBuf {
    deck_engine::config::Config::dir_of(&deck_engine::config::Config::default_path())
}
