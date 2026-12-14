//! `BlastStore`: the index queries the blast walk runs.

use crate::{BlastNode, IncomingEdge};
use std::collections::{BTreeSet, HashMap};
use graph_data::GraphError;

/// The queries the blast walk runs. A trait so the walk can be tested over a fake.
pub trait BlastStore {
    /// The `file` node for a path relative to the project root, or `None` when the file is not indexed.
    fn file_node(&self, path: &str) -> Result<Option<BlastNode>, GraphError>;

    /// Symbols in `path` whose span overlaps lines `start..=end`, seed kinds only, ordered by start line, end line
    /// descending (outermost first at a shared start line), then id.
    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<BlastNode>, GraphError>;

    /// Edges of the given kinds pointing at any of `target_ids`, ordered by target, kind, source, each flagged
    /// when it is a questionable call.
    fn incoming_edges(&self, target_ids: &[String], kinds: &[&str]) -> Result<Vec<IncomingEdge>, GraphError>;

    /// The nodes for `ids`; ids with no node are absent from the result.
    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<BlastNode>, GraphError>;

    /// Per target id, the file paths of the sources of every incoming edge of any kind whose source node is in
    /// the index. Feeds the area test signal, including `contains` and other kinds the walk does not follow.
    fn incoming_source_paths(
        &self,
        target_ids: &[String],
    ) -> Result<HashMap<String, BTreeSet<String>>, GraphError>;

    /// Per target id, the number of incoming edges of any kind, for hub ranking.
    fn in_degree(&self, target_ids: &[String]) -> Result<HashMap<String, u32>, GraphError>;
}
