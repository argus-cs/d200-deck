use crate::state::{CmdResult, DeckState};
use deck_engine::config::Config;
use deck_engine::runtime::Command;
use tauri::State;

/// Opens config.json in the app Windows uses for .json files.
#[tauri::command]
pub async fn open_config() -> CmdResult<()> {
    open(Config::default_path().display().to_string(), None)
}

#[tauri::command]
pub fn get_config() -> CmdResult<Config> {
    Ok(Config::load_or_create(&Config::default_path())?)
}

/// Validates, writes config.json and has the engine apply it right away.
/// Nothing reaches the file unless it is valid. Returns it as written, so the
/// window can tell its own save from a hand edit when the engine reloads.
#[tauri::command]
pub fn save_config(state: State<DeckState>, config: Config) -> CmdResult<Config> {
    config.validate()?;
    config.save(&Config::default_path())?;
    state.send(Command::Reload);
    Ok(config)
}

fn open(target: String, args: Option<String>) -> CmdResult<()> {
    Ok(deck_engine::actions::execute(&deck_engine::config::Action::Open { target, args, watch: false })?)
}
