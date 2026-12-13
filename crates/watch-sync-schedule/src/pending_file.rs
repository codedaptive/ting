//! `PendingFile`: a file changed on disk that the index has not caught up with.

/// The fork's `PendingFile`, for the stale-result banners: a source file the watcher saw an event for, not yet
/// covered by a sync that committed. Cheap to read; the banner marks results in this file "read it directly".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingFile {
    /// Root-relative, `/`-separated.
    pub path: String,
    /// Wall-clock milliseconds of the first event seen for it since the sync that last covered it.
    pub first_seen_ms: i64,
    /// Wall-clock milliseconds of its latest event.
    pub last_seen_ms: i64,
    /// A sync covering it is running and began after its latest event, so that sync will take the edit in. False
    /// while it waits in the debounce (or for a retry).
    pub indexing: bool,
}
