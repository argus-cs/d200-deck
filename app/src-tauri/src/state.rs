use std::collections::HashSet;
use std::sync::mpsc::Receiver;
use std::sync::{Mutex, OnceLock};
use deck_engine::runtime::{Command, Engine, Status};
use serde::Serialize;
use tauri::async_runtime;

#[derive(Default)]
pub struct DeckState {
    pub engine: OnceLock<Engine>,
    pub status: Mutex<Status>,
    /// The addons being installed or removed, by id or folder.
    pub addon_jobs: Mutex<HashSet<String>>,
}

impl DeckState {
    pub fn send(&self, command: Command) {
        if let Some(engine) = self.engine.get() {
            engine.send(command);
        }
    }
}

/// An addon being installed or removed, until this goes.
pub struct AddonJob<'a> {
    jobs: &'a Mutex<HashSet<String>>,
    name: String,
}

impl<'a> AddonJob<'a> {
    /// `None` while another job has this addon.
    pub fn start(state: &'a DeckState, name: &str) -> Option<Self> {
        let jobs = &state.addon_jobs;
        jobs.lock().unwrap().insert(name.to_string()).then(|| Self { jobs, name: name.to_string() })
    }
}

impl Drop for AddonJob<'_> {
    fn drop(&mut self) {
        self.jobs.lock().unwrap().remove(&self.name);
    }
}

/// What a command failed with, for the window: the whole chain of causes
/// (`{e:#}`), as the error text it shows.
pub struct CmdError(pub String);

pub type CmdResult<T> = Result<T, CmdError>;

impl<E: Into<anyhow::Error>> From<E> for CmdError {
    fn from(e: E) -> Self {
        CmdError(format!("{:#}", e.into()))
    }
}

impl Serialize for CmdError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

/// Drawing, downloads and disk work on a worker thread, not the async ones.
pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> CmdResult<T> {
    Ok(async_runtime::spawn_blocking(work).await??)
}

/// What the engine says about a command it answers. It takes commands every
/// tenth of a second, with or without the device.
pub fn engine_answer(answer: Receiver<anyhow::Result<()>>) -> anyhow::Result<()> {
    answer.recv_timeout(std::time::Duration::from_secs(60)).map_err(|_| anyhow::anyhow!("o motor não respondeu"))?
}
