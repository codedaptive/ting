//! The rebuild lock's file name.

/// `rebuild.pid`: taken by an index rebuild (a cold build, a seed, `index`) before it asks the server to let go
/// of the project, so a tool call in the gap cannot reopen the index.
pub const REBUILD_LOCK_FILE: &str = "rebuild.pid";
