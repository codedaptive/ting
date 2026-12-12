//! `FileWatcher::start`: begin watching a project root.

use ::shared::git::canonical_path;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};

use super::classify_watch_error::classify_watch_error;
use super::degrade_reasons::exhaustion_reason;
use super::run_worker::run_worker;
use super::shared_status::SharedStatus;
use super::watch_error_kind::WatchErrorKind;
use super::watch_state::WatchState;
use super::worker_message::WorkerMessage;
use super::{ChangeSet, FileWatcher, WatchOptions, WatchStartError};
use crate::watch_disabled_reason;

impl FileWatcher {
    pub fn start(
        root: &Path,
        options: WatchOptions,
        on_change: impl FnMut(ChangeSet) + Send + 'static,
    ) -> Result<FileWatcher, WatchStartError> {
        if let Some(reason) = watch_disabled_reason(root, &options.probe) {
            return Err(WatchStartError::Disabled(reason));
        }
        std::fs::canonicalize(root).map_err(|e| WatchStartError::Failed(format!("{}: {e}", root.display())))?;
        let root = canonical_path(root);
        if !root.is_dir() {
            return Err(WatchStartError::Failed(format!("{} is not a folder", root.display())));
        }
        let (messages, inbox) = mpsc::channel();
        let shared = Arc::new(SharedStatus::default());
        let mut state = WatchState::new(&root, &options, Box::new(on_change), shared.clone());
        let events = messages.clone();
        match notify::recommended_watcher(move |event| {
            let _ = events.send(WorkerMessage::Event(event));
        }) {
            Ok(watcher) => state.watcher = Some(Box::new(watcher)),
            Err(error) if classify_watch_error(&error) == WatchErrorKind::Exhausted => {
                let reason = exhaustion_reason();
                state.degrade(&reason);
                return Err(WatchStartError::Degraded(reason));
            }
            Err(error) => return Err(WatchStartError::Failed(error.to_string())),
        }
        state.install()?;
        shared.running.store(true, Ordering::SeqCst);
        let worker = std::thread::Builder::new()
            .name("tessera-watcher".into())
            .spawn(move || run_worker(state, inbox))
            .map_err(|e| WatchStartError::Failed(e.to_string()))?;
        Ok(FileWatcher { messages, worker: Some(worker), shared })
    }
}
