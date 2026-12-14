//! `OrphansStore`: the index reads `find_orphans` makes (fork store.ts `OrphansStore`).

use super::{FailedRef, IncomingUse, NodeDetail, OrphanNode};
use std::collections::{BTreeSet, HashMap};
use graph_data::GraphError;

/// The index as `find_orphans` reads it. Maps answer only for the ids they hold an entry for; a missing id is read
/// as having none.
pub trait OrphansStore {
    /// The indexed content hash, absent when the path has no file record.
    fn indexed_hash(&self, path: &str) -> Result<Option<String>, GraphError>;
    /// Overlapping seeds, ordered by first line, then longest span, then id. Both bounds are inclusive.
    /// Seeds carry lines only. Load selected ids together for language and columns.
    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<OrphanNode>, GraphError>;
    /// The nodes with these ids.
    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<OrphanNode>, GraphError>;
    /// The columns and language of these nodes, by id.
    fn details(&self, ids: &[String]) -> Result<HashMap<String, NodeDetail>, GraphError>;
    /// Edges into the targets, excluding containment and export.
    fn incoming_uses(&self, target_ids: &[String]) -> Result<Vec<IncomingUse>, GraphError>;
    /// Per child id, the ids of the nodes holding it by a `contains` edge (one level).
    fn parents(&self, child_ids: &[String]) -> Result<HashMap<String, Vec<String>>, GraphError>;
    /// Every node named one of `names` whose kind is one of `kinds`.
    fn types_named(&self, names: &[String], kinds: &[&str]) -> Result<Vec<OrphanNode>, GraphError>;
    /// Per source id, the ids its `implements` / `extends` edges point at.
    fn conformances(&self, source_ids: &[String]) -> Result<HashMap<String, Vec<String>>, GraphError>;
    /// Per container id, the names of the nodes it holds by a `contains` edge.
    fn member_names(&self, container_ids: &[String]) -> Result<HashMap<String, BTreeSet<String>>, GraphError>;
    /// Per node id, the names of its failed `extends` / `implements` references (types the index did not resolve).
    fn external_conformances(&self, node_ids: &[String]) -> Result<HashMap<String, Vec<String>>, GraphError>;
    /// The failed unresolved references whose `name_tail` is one of `names`.
    fn failed_refs_named(&self, names: &[String]) -> Result<Vec<FailedRef>, GraphError>;
}
