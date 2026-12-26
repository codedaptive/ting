use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::event_filter::EventFilter;
use super::max_dir_watches::max_dir_watches;
use super::pending_set::PendingSet;
use super::shared_status::SharedStatus;
use super::watch_state::WatchState;
use super::{ChangeSet, WatchOptions};

impl WatchState {
    pub(super) fn new(
        root: &Path,
        options: &WatchOptions,
        on_change: Box<dyn FnMut(ChangeSet) + Send>,
        shared: Arc<SharedStatus>,
    ) -> WatchState {
        let source = options.scan_config.clone().unwrap_or_else(|| {
            let root = root.to_path_buf();
            Arc::new(move || crate::project_index::project_scan_config(&root, None))
        });
        let filter = EventFilter::build(root, source);
        *shared.scope.lock().unwrap_or_else(|e| e.into_inner()) = Some(filter.scope.clone());
        WatchState {
            root: root.to_path_buf(),
            recursive: cfg!(any(target_os = "macos", windows)),
            filter,
            pending: PendingSet::default(),
            watcher: None,
            known_dirs: HashMap::new(),
            watched: HashMap::new(),
            max_watches: max_dir_watches(std::env::var("CCTING_MAX_DIR_WATCHES").ok().as_deref()),
            cap_warned: false,
            inotify_limit_warned: false,
            debounce: options.debounce,
            flush_at: None,
            tree_refresh_at: None,
            gone_checks: HashMap::new(),
            quiet_since: None,
            on_change,
            on_degraded: options.on_degraded.clone(),
            on_seen: options.on_seen.clone(),
            is_unchanged: options.is_unchanged.clone(),
            is_recorded: options.is_recorded.clone(),
            shared,
            stopped: false,
        }
    }
}
