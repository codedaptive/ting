//! `FileWatcher::start`: begin watching a project root.

use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};

use watcher_worker::run_worker;
use super::SharedStatus;
use super::WatchState;
use watcher_worker::WorkerMessage;
use super::{ChangeSet, FileWatcher, WatchOptions, WatchStartError};
use watcher_policy::{max_dir_watches, watch_disabled_reason};

impl FileWatcher {
    /// Starts watching `root` (the work tree's top level). Returns once the watches are in place, so changes made
    /// after it returns are reported; there is no initial crawl and no event for files already on disk (catching up
    /// with them is the sync engine's start-up job). `on_change` runs on the watcher's thread, once per burst.
    ///
    /// Refused when the watch policy turns watching off, when the root is not a readable folder, or when watch
    /// resources are exhausted (then `on_degraded` is also called).
    pub fn start(
        root: &Path,
        options: WatchOptions,
        on_change: impl FnMut(ChangeSet) + Send + 'static,
    ) -> Result<FileWatcher, WatchStartError> {
        if let Some(reason) = watch_disabled_reason(root, &options.probe) {
            return Err(WatchStartError::Disabled(reason));
        }
        let root = std::fs::canonicalize(root).map_err(|e| WatchStartError::Failed(format!("{}: {e}", root.display())))?;
        if !root.is_dir() {
            return Err(WatchStartError::Failed(format!("{} is not a folder", root.display())));
        }
        let (messages, inbox) = mpsc::channel();
        let shared = Arc::new(SharedStatus::default());
        let mut state = WatchState::new(&root, &options, Box::new(on_change), shared.clone(),
            cfg!(any(target_os = "macos", windows)),
            max_dir_watches(std::env::var("CCTING_MAX_DIR_WATCHES").ok().as_deref()),
        );
        let events = messages.clone();
        let watcher = notify::recommended_watcher(move |event| {
            let _ = events.send(WorkerMessage::Event(event));
        });
        state.install(watcher.map(|w| Box::new(w) as Box<dyn notify::Watcher + Send>))?;
        shared.running.store(true, Ordering::SeqCst);
        let worker = std::thread::Builder::new()
            .name("tessera-watcher".into())
            .spawn(move || run_worker(state, inbox))
            .map_err(|e| WatchStartError::Failed(e.to_string()))?;
        Ok(FileWatcher { messages, worker: Some(worker), shared })
    }
}
