//! `DriverShared`: what the driver's thread and the `WatchSync` handle share.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use super::driver_message::DriverMessage;
use watch_sync_schedule::WatchSyncState;
use super::WatchSyncOptions;
use watcher_runtime::FileWatcher;

/// The state (also held by the watcher's `on_seen`, hence its own `Arc`), the live watcher (`None` while
/// degraded), and what a restart needs: the root, the options with the driver's hooks in place, and the inbox.
pub(super) struct DriverShared {
    pub(super) root: PathBuf,
    pub(super) options: WatchSyncOptions,
    pub(super) state: Arc<Mutex<WatchSyncState>>,
    pub(super) watcher: Mutex<Option<FileWatcher>>,
    pub(super) messages: Sender<DriverMessage>,
}
