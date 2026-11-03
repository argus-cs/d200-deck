// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tray;
mod update;
mod state;
mod window;
mod addon_runner;
mod commands;

use deck_engine::config::Config;
use deck_engine::runtime;
use tauri::{Emitter, Manager, RunEvent};
use tauri_plugin_autostart::MacosLauncher;

use state::DeckState;
use window::{show_window, window_state_flags, HIDDEN_FLAG};
use addon_runner::{enable_steam_addon, plain_path, run_addon};
use commands::{deck::*, config::*, media::*, addons::*, system::*, iconify::*};

fn main() {
    if let Some(code) = run_addon() {
        std::process::exit(code);
    }
    deck_engine::logging::init(&addon_runner::config_dir());
    enable_steam_addon();
    let hidden = std::env::args().any(|arg| arg == HIDDEN_FLAG);

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_window(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_FLAG])))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::default().with_state_flags(window_state_flags()).build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(DeckState::default())
        .manage(update::Updates::default())
        .setup(move |app| {
            let handle = app.handle().clone();
            let screen_handle = app.handle().clone();
            let activity_handle = app.handle().clone();
            let bundled = app.path().resource_dir().ok().map(|dir| plain_path(dir).join("addons"));
            let engine = runtime::spawn(
                Config::default_path(),
                bundled,
                move |status| {
                    *handle.state::<DeckState>().status.lock().unwrap() = status.clone();
                    let _ = handle.emit("status", status);
                    let (tray_handle, status) = (handle.clone(), status.clone());
                    let _ = handle.run_on_main_thread(move || tray::update(&tray_handle, &status));
                },
                move |screen| {
                    screen_handle.state::<DeckState>().status.lock().unwrap().screen = screen.clone();
                    let _ = screen_handle.emit("screen", screen);
                },
                move |activity| {
                    let _ = activity_handle.emit("activity", activity);
                },
            );
            let _ = app.state::<DeckState>().engine.set(engine);
            tray::build(app.handle())?;
            update::start(app.handle());
            if !hidden {
                show_window(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            set_paused,
            resend,
            simulate,
            open_config,
            get_config,
            save_config,
            render_icon,
            render_key,
            render_screen,
            glyphs,
            running_apps,
            audio_devices,
            iconify_sets,
            iconify_icons,
            iconify_search,
            iconify_samples,
            iconify_save,
            pick_image,
            pick_file,
            app_icon,
            pick_app_icon,
            site_icon,
            extension_folder,
            open_extension_folder,
            open_edge_extensions,
            addon_options,
            addon_icon,
            rescan_addons,
            retry_addon,
            addon_catalog,
            install_addon,
            remove_addon,
            open_addon_page,
            open_addons_folder,
            open_addons_guide,
            open_log,
            update::get_update,
            update::check_update,
            update::install_update
        ])
        .build(tauri::generate_context!())
        .expect("o D200 Deck não iniciou");

    app.run(|_, event| {
        if let RunEvent::ExitRequested { code: None, api, .. } = event {
            api.prevent_exit();
        }
    });
}
