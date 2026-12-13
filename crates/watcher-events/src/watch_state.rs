//! `WatchState`: everything the watcher's thread owns.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use watcher_scope::EventFilter;
use watcher_bursts::PendingSet;
use super::shared_status::SharedStatus;
use super::ChangeSet;

/// The worker passes notifications to `handle_event` and runs `tick` when a deadline is due.
/// The backend is absent before installation and after the watcher degrades.
pub struct WatchState {
    /// Canonical, so the paths the OS reports (real paths on macOS) line up with it.
    pub(super) root: PathBuf,
    /// One recursive stream on the root (macOS, Windows) rather than one watch per folder (Linux, where `notify`'s
    /// recursive mode would also watch ignored trees such as `node_modules/`, one inotify watch per folder).
    pub(super) recursive: bool,
    pub(super) filter: EventFilter,
    pub(super) pending: PendingSet,
    pub(super) watcher: Option<Box<dyn notify::Watcher + Send>>,
    /// Every folder in scope, logical path to real path (see `WatchTree::dirs`).
    pub(super) known_dirs: HashMap<PathBuf, PathBuf>,
    /// The folder watches in place besides the root's recursive stream, logical path to the real path watched.
    pub(super) watched: HashMap<PathBuf, PathBuf>,
    pub(super) max_watches: usize,
    pub(super) cap_warned: bool,
    /// Set at the first inotify-limit failure: warned once, and no more watches are tried this session, since every
    /// further one would fail too.
    pub(super) inotify_limit_warned: bool,
    pub(super) debounce: Duration,
    pub(super) flush_at: Option<Instant>,
    pub(super) tree_refresh_at: Option<Instant>,
    /// Watched folders (the root included) that reported their own path, each with when to check it is still there.
    pub(super) gone_checks: HashMap<PathBuf, Instant>,
    /// When the current hold for a git operation began.
    pub(super) quiet_since: Option<Instant>,
    pub(super) on_change: Box<dyn FnMut(ChangeSet) + Send>,
    pub(super) on_degraded: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    /// `WatchOptions::on_seen` and `is_unchanged`.
    pub(super) on_seen: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    pub(super) is_unchanged: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    pub(super) shared: Arc<SharedStatus>,
    /// Set by a degrade: the worker loop exits.
    pub(super) stopped: bool,
}

impl WatchState {
    /// Mark the worker inactive when its message loop ends.
    pub fn worker_exited(&self) {
        self.shared.running.store(false, std::sync::atomic::Ordering::SeqCst);
    }

    /// A degraded worker must exit its event loop.
    pub fn is_stopped(&self) -> bool {
        self.stopped
    }
}
