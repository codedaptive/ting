//! `WatchOptions`: how a `FileWatcher` is set up.

use std::sync::Arc;
use std::time::Duration;

use ::source_data::ScanConfig;
use ::shared_model::Language;
use crate::WatchProbe;

/// The fork's `WatchOptions`, without the sync callbacks: the watcher syncs nothing, it hands change sets on.
#[derive(Clone)]
pub struct WatchOptions {
    /// Quiet time after the last event before a burst of more than two paths is emitted (smaller bursts use the
    /// quick window). Default 2 s; `from_env` reads `CCTING_WATCH_DEBOUNCE_MS`.
    pub debounce: Duration,
    /// Explicit scan source, authoritative even when it returns empty settings. `None` loads the watched root's
    /// `ccting.json`. The source is called at start and again whenever a scope file changes.
    pub scan_config: Option<Arc<dyn Fn() -> ScanConfig<Language> + Send + Sync>>,
    /// Called once, with the fork's actionable text, when live watching degrades for good (watch resources
    /// exhausted, the project folder gone), so a host can tell the user the index no longer follows edits.
    pub on_degraded: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    /// Called on the watcher's thread with a source file's root-relative path as each of its events arrives, before
    /// the debounce, so a host can mark the file stale at once (the fork's `pendingFiles`, set in `handleChange`).
    pub on_seen: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    /// Asked for a source file's root-relative path before its event joins the burst: true drops the event, because
    /// the file's size and modification time still match the index's record. Windows reports last-access updates
    /// as changes, so a read would otherwise look like an edit (see `is_file_state_current`). A guard that cannot
    /// tell answers false, keeping the event. Default `None`: every event counts.
    pub is_unchanged: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    /// The inputs of `watch_disabled_reason`; the default reads the process.
    pub probe: WatchProbe,
}
