//! `IndexStatusFacts`: what status reports about how and when the index was built.

use shared_model::IndexHealth;

use crate::framework_changes::FrameworkChanges;
use crate::index_state::IndexState;

/// The index facts the fork's `codegraph status` prints (`4fdda779`, `src/bin/codegraph.ts`:1253,1322), read from
/// the store's metadata and file records (`src/index.ts`:1097-1117, 2184-2215, 2992-3013).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexStatusFacts {
    /// How the last full index run ended (`index_repo` writes it). `None`: no marker is written (the index predates
    /// it) or its value is not one of the four state names; callers omit the line.
    pub state: Option<IndexState>,
    /// The `indexed_with_version` stamp as stored.
    pub built_with_version: Option<String>,
    /// The `indexed_with_extraction_version` stamp, read as the fork's `parseInt` reads it.
    pub built_with_extraction_version: Option<i64>,
    /// The fork's `isIndexStale`: an index exists and its extraction stamp is absent or older than this build's.
    pub stale: bool,
    /// Frameworks found or lost since the last full index. `None`: no change found, which includes no marker written
    /// (the index predates them); callers omit the line.
    pub frameworks_changed: Option<FrameworkChanges>,
    /// `stale` or `frameworks_changed` is set (`src/bin/codegraph.ts`:1322).
    pub reindex_recommended: bool,
    /// Files whose symbols are missing although their content hash is current.
    pub health: IndexHealth,
}
