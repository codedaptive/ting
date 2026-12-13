//! `FileWatcher`: the live watch of one project root.

use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread::JoinHandle;

use super::SharedStatus;
use watcher_worker::WorkerMessage;

/// The fork's `FileWatcher`, without the sync it scheduled: it watches a root with the index's own scope rules,
/// debounces and coalesces bursts, holds them while a git operation runs, and hands each burst to the `on_change`
/// callback given to `start` as one `ChangeSet`. That callback is where the sync engine plugs in.
///
/// Resource use is bounded: one recursive stream (plus capped streams for linked folders) on macOS and Windows, one
/// inotify watch per folder in scope on Linux, never one per file. The work runs on a thread of its own; stopping
/// (or dropping) the handle ends it.
pub struct FileWatcher {
    pub(super) messages: Sender<WorkerMessage>,
    pub(super) worker: Option<JoinHandle<()>>,
    pub(super) shared: Arc<SharedStatus>,
}
