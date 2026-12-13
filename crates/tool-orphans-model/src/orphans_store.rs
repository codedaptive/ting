//! `OrphansStore`: the index reads `find_orphans` makes (fork store.ts `OrphansStore`).

use super::{FailedRef, IncomingUse, NodeDetail, OrphanNode};
use std::collections::{BTreeSet, HashMap};
use store::StoreError;
use tool_support::queries_shared::BlastNode;

/// The index as `find_orphans` reads it. Maps answer only for the ids they hold an entry for; a missing id is read
/// as having none.
pub trait OrphansStore {
    /// The nodes of `path` whose line span overlaps `start..=end`.
    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<BlastNode>, StoreError>;
    /// The nodes with these ids.
    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<BlastNode>, StoreError>;
    /// The columns and language of these nodes, by id.
    fn details(&self, ids: &[String]) -> Result<HashMap<String, NodeDetail>, StoreError>;
    /// The edges pointing at any of `target_ids`. `find_orphans` itself drops `contains` and `exports` edges, which
    /// are never uses.
    fn incoming_uses(&self, target_ids: &[String]) -> Result<Vec<IncomingUse>, StoreError>;
    /// Per child id, the ids of the nodes holding it by a `contains` edge (one level).
    fn parents(&self, child_ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError>;
    /// Every node named one of `names` whose kind is one of `kinds`.
    fn types_named(&self, names: &[String], kinds: &[&str]) -> Result<Vec<OrphanNode>, StoreError>;
    /// Per source id, the ids its `implements` / `extends` edges point at.
    fn conformances(&self, source_ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError>;
    /// Per container id, the names of the nodes it holds by a `contains` edge.
    fn member_names(&self, container_ids: &[String]) -> Result<HashMap<String, BTreeSet<String>>, StoreError>;
    /// Per node id, the names of its failed `extends` / `implements` references (types the index did not resolve).
    fn external_conformances(&self, node_ids: &[String]) -> Result<HashMap<String, Vec<String>>, StoreError>;
    /// The failed unresolved references whose `name_tail` is one of `names`.
    fn failed_refs_named(&self, names: &[String]) -> Result<Vec<FailedRef>, StoreError>;
}
