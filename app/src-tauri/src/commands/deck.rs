use crate::state::DeckState;
use deck_engine::rules::Simulation;
use deck_engine::runtime::{Command, Status};
use tauri::State;

#[tauri::command]
pub fn get_status(state: State<DeckState>) -> Status {
    state.status.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_paused(state: State<DeckState>, paused: bool) {
    state.send(Command::Pause(paused));
}

#[tauri::command]
pub fn resend(state: State<DeckState>) {
    state.send(Command::Resend);
}

#[tauri::command]
pub fn simulate(state: State<DeckState>, simulation: Option<Simulation>) {
    state.send(Command::Simulate(simulation));
}
