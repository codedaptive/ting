//! `NodeCatalog`: the store's node catalog held in memory for the searches that are not full-text.

use ::graph_data::CatalogNode;
use std::collections::{BTreeMap, HashMap};

/// Every node's catalog columns (`Store::node_catalog_after`) in row order, and the lookups the fork's SQL answers
/// from its indexes: by exact name (`idx_nodes_name`), by ASCII-lowercased name (`idx_nodes_lower_name`), the distinct
/// names in byte order (what `SELECT DISTINCT name` reads off `idx_nodes_name`), and the lowercased, newline-joined
/// lists the fork's gates search with `includes` (`fuzzyNames`, `loweredNodePaths`, `readQualifiedNameRuns`).
///
/// It also holds the store's segment vocabulary (`segment_vocab`), read at the same revision, which the segment seeds
/// and the miss diagnostics read.
///
/// LIKE, fuzzy, filter-only and the exact-name supplement read it, and FTS hits take their row order from it (their
/// columns come from the store's nodes). `Default` is empty and never loaded; `refresh` loads it and reloads it
/// whenever `Store::revision` has moved.
#[derive(Debug, Clone, Default)]
pub struct NodeCatalog {
    /// The `Store::revision` the rows were read at; `None` before the first load.
    pub(super) revision: Option<u64>,
    /// The nodes in row order.
    pub(super) rows: Vec<CatalogNode>,
    /// Node id to its place in `rows`.
    pub(super) by_id: HashMap<String, usize>,
    /// Name to the places of its nodes in `rows`, ascending.
    pub(super) by_name: HashMap<String, Vec<usize>>,
    /// ASCII-lowercased name (SQLite's `lower()`) to the places of its nodes in `rows`, ascending.
    pub(super) by_lower_name: HashMap<String, Vec<usize>>,
    /// The distinct names, in byte order.
    pub(super) names: Vec<String>,
    /// `names` lowercased (JavaScript's `toLowerCase`), same order.
    pub(super) lowered_names: Vec<String>,
    /// `lowered_names`, each followed by a newline.
    pub(super) lowered_names_joined: String,
    /// The distinct file paths, lowercased, each followed by a newline.
    pub(super) lowered_paths_joined: String,
    /// The distinct runs of `[a-z0-9]` in the lowercased qualified names, newline-joined.
    pub(super) qualified_runs_joined: String,
    /// The store's `name_segment_vocab` rows as of `revision`: segment to its names, both in byte order. Names whose
    /// nodes are gone stay until the store prunes them, so a name here may have no row in `rows`.
    pub(super) segment_vocab: BTreeMap<String, Vec<String>>,
}

impl NodeCatalog {
    /// The store row id used to break ties between FTS hits, absent for nodes outside this revision.
    pub fn row_id(&self, id: &str) -> Option<i64> {
        self.by_id.get(id).map(|&at| self.rows[at].row_id)
    }

    /// Check a name using ASCII case folding.
    pub fn has_lower_name(&self, name: &str) -> bool {
        self.by_lower_name.contains_key(&name.to_ascii_lowercase())
    }

    /// Retain each live id once in catalog order.
    pub fn ordered_live_ids(&self, ids: Vec<String>) -> Vec<String> {
        let mut ids = ids
            .into_iter()
            .filter(|id| self.by_id.contains_key(id))
            .collect::<Vec<_>>();
        ids.sort_by_key(|id| self.by_id.get(id).copied().unwrap_or(usize::MAX));
        ids.dedup();
        ids
    }
}
