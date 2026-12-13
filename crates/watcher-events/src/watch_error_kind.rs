//! `WatchErrorKind`: the watch failures the watcher treats differently.

/// `classify_watch_error`'s answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WatchErrorKind {
    /// The process is out of file descriptors or OS watch streams (EMFILE, ENFILE): every further watch would fail
    /// too, so the watcher degrades.
    Exhausted,
    /// Linux's inotify watch budget is spent (`fs.inotify.max_user_watches`): the watches already in place keep
    /// working, so the watcher warns once and stops adding watches.
    InotifyLimit,
    /// Anything else (a folder removed or unreadable): that one watch is skipped.
    Other,
}
