//! `WatchStartError`: why a `FileWatcher` did not start.

/// The fork's `start()` returning false, with the reason kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchStartError {
    /// The watch policy turned watching off (`watch_disabled_reason`'s text); git hooks or a manual sync cover it.
    Disabled(String),
    /// Watch resources were exhausted while setting up; `on_degraded` was called with the same text.
    Degraded(String),
    /// Anything else: the root is missing or unreadable, or the OS refused the watch.
    Failed(String),
}
