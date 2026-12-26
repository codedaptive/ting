use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::event_filter::EventFilter;
use super::pending_set::PendingSet;
use super::shared_status::SharedStatus;
use super::ChangeSet;

pub(super) struct WatchState {
    pub(super) root: PathBuf,
    pub(super) recursive: bool,
    pub(super) filter: EventFilter,
    pub(super) pending: PendingSet,
    pub(super) watcher: Option<Box<dyn notify::Watcher + Send>>,
    pub(super) known_dirs: HashMap<PathBuf, PathBuf>,
    pub(super) watched: HashMap<PathBuf, PathBuf>,
    pub(super) max_watches: usize,
    pub(super) cap_warned: bool,
    pub(super) inotify_limit_warned: bool,
    pub(super) debounce: Duration,
    pub(super) flush_at: Option<Instant>,
    pub(super) tree_refresh_at: Option<Instant>,
    pub(super) gone_checks: HashMap<PathBuf, Instant>,
    pub(super) quiet_since: Option<Instant>,
    pub(super) on_change: Box<dyn FnMut(ChangeSet) + Send>,
    pub(super) on_degraded: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    pub(super) on_seen: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    pub(super) is_unchanged: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    pub(super) is_recorded: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    pub(super) shared: Arc<SharedStatus>,
    pub(super) stopped: bool,
}
