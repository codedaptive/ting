//! `IndexBuildFacts`: how the last index run ended, which build made the index, and whether it is stale.

use crate::index_state::IndexState;

/// The index build facts (`4fdda779`, `src/index.ts`:2184-2215; the fork's MCP `status` reports the stamps and
/// `isIndexStale`, `src/mcp/tools.ts`:9531-9536), read from the store's metadata and its last-indexed time only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexBuildFacts {
    /// How the last full index run ended (`index_repo` writes it). `None`: no marker is written (the index predates
    /// it) or its value is not one of the four state names; callers omit the line.
    pub state: Option<IndexState>,
    /// The `indexed_with_version` stamp as stored.
    pub built_with_version: Option<String>,
    /// The `indexed_with_extraction_version` stamp, read as the fork's `parseInt` reads it.
    pub built_with_extraction_version: Option<i64>,
    /// The fork's `isIndexStale`: an index exists and its extraction stamp is absent or older than this build's.
    pub stale: bool,
}
