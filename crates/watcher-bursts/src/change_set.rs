//! `ChangeSet`: one coalesced burst of changes, as the watcher hands it on.

/// The files a burst of events changed, root-relative and `/`-separated, each list sorted. Classified when the
/// burst is emitted, from what is on disk then: a path that is gone is `removed`; one whose first event in the burst
/// was a create is `added`; any other is `changed`. macOS's event flags accumulate (a file written just before the
/// burst can report a create, a deleted one a create and a remove), so the create marker is a hint: a consumer
/// treats `added` and `changed` alike (both mean "read it again"), and a `removed` path it never indexed is a no-op.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeSet {
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    /// The lists do not fully describe the change: a folder was removed or appeared (its files have no events of
    /// their own), the watch scope changed (`.gitignore`, `ccting.json`), or the OS dropped events. The consumer
    /// reconciles the whole tree against disk. A fold sets it when one of its paths is a scope file by name
    /// (`is_scope_file`).
    pub full_rescan: bool,
}
