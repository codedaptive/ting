//! `INDEXED_DIRTY_PATHS_KEY`: the metadata key of the uncommitted paths the index holds.

/// The store metadata key holding `{"commit": <stamp>, "paths": [...]}`: the paths whose indexed content may differ
/// from the commit in `INDEXED_AT_COMMIT_KEY` (the fork's `indexed_dirty_paths`). The commit inside lets a reader
/// reject a set written for another stamp.
pub const INDEXED_DIRTY_PATHS_KEY: &str = "indexed_dirty_paths";
