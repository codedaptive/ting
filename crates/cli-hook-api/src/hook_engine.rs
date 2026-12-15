//! `HookEngine`: what the hook asks of a project's index before reading it.

use std::path::Path;

use super::hook_index::HookIndex;

/// Access to the index of the project at a root, in the data folder the engine was made for (the request's).
pub trait HookEngine<M> {
    /// Whether an index rebuild in another process owns the project's index at `root`.
    fn rebuild_in_progress(&self, root: &Path) -> bool;
    /// The project's index opened for reading; `None` when it cannot be opened.
    fn open(&self, root: &Path) -> Option<Box<dyn HookIndex<M>>>;
}
