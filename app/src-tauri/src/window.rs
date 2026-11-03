use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_window_state::{StateFlags, WindowExt};

/// Passed by the "start with Windows" entry: start in the tray, no window.
pub const HIDDEN_FLAG: &str = "--hidden";
/// Passed by the engine to run an addon that lives in this executable
/// (`$app` in its addon.json): `--addon steam`.
pub const ADDON_FLAG: &str = "--addon";
pub const MAIN_WINDOW: &str = "main";

/// Shows the window, creating it again if it was closed: a closed window
/// frees its WebView while the engine keeps running in the tray.
pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let built = WebviewWindowBuilder::new(app, MAIN_WINDOW, WebviewUrl::default())
        .title("D200 Deck")
        .inner_size(1280.0, 860.0)
        .min_inner_size(960.0, 640.0)
        .center()
        // The app draws its own title bar with the window buttons.
        .decorations(false)
        // Tauri's file-drop handling blocks HTML drag and drop on Windows.
        .disable_drag_drop_handler()
        // Shown after the saved position is applied, so it doesn't jump.
        .visible(false)
        .build();
    match built {
        Ok(window) => {
            let _ = window.restore_state(window_state_flags());
            let _ = window.show();
            let _ = window.set_focus();
        }
        Err(e) => log::warn!("a janela não abriu: {e}"),
    }
}

/// Position, size and maximized are remembered; visibility is ours to decide.
pub fn window_state_flags() -> StateFlags {
    StateFlags::all() - StateFlags::VISIBLE
}
