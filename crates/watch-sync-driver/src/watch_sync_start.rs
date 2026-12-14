//! `WatchSync::start`: watch a root and keep its index in step.

use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};

use super::driver_shared::DriverShared;
use watch_sync_hooks::driver_watch_options;
use super::run_driver::run_driver;
use super::start_watcher::start_watcher;
use watch_sync_schedule::WatchSyncState;
use super::{SyncRunner, WatchSync, WatchSyncOptions};
use watcher_events::WatchStartError;

impl WatchSync {
    /// Starts the watcher on `root` (see `FileWatcher::start`: refused when the policy turns watching off, the root
    /// is not a folder, or watch resources are exhausted) and the driver thread that runs `runner` for its change
    /// sets. No sync runs at start: catching up with what changed before is the host's start-up job.
    pub fn start(root: &Path, options: WatchSyncOptions, runner: SyncRunner) -> Result<WatchSync, WatchStartError> {
        let root = std::fs::canonicalize(root).map_err(|e| WatchStartError::Failed(format!("{}: {e}", root.display())))?;
        let state = Arc::new(Mutex::new(WatchSyncState::new(options.watch.debounce)));
        let watch = driver_watch_options(Arc::new(source_files::DiskSource), &root, &options, &state);
        let options = WatchSyncOptions { watch, ..options };
        let (messages, inbox) = mpsc::channel();
        let shared = Arc::new(DriverShared { root, options, state, watcher: Mutex::new(None), messages });
        let watcher = start_watcher(&shared)?;
        *shared.watcher.lock().unwrap_or_else(|e| e.into_inner()) = Some(watcher);
        let for_driver = shared.clone();
        let driver = std::thread::Builder::new()
            .name("tessera-watch-sync".into())
            .spawn(move || run_driver(for_driver, inbox, runner))
            .map_err(|e| WatchStartError::Failed(e.to_string()))?;
        Ok(WatchSync { shared, driver: Some(driver) })
    }
}
