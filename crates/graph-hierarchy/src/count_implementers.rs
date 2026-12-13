//! `count_implementers`: how many distinct types extend or implement a type.

use std::collections::HashSet;

use graph_reader::GraphReader;

use super::hierarchy_edge_kinds::HIERARCHY_EDGE_KINDS;

/// The number of DISTINCT types with an `extends` or `implements` edge into `type_id`: a class tied by both a
/// parsed `extends` and a synthesized `implements` is one implementation, so the count agrees with the fan
/// `build_type_hierarchy` lists.
pub fn count_implementers(reader: &dyn GraphReader, type_id: &str) -> usize {
    let edges = reader.incoming_edges_to(&[type_id.to_string()], &HIERARCHY_EDGE_KINDS);
    edges
        .iter()
        .map(|e| e.source.as_str())
        .collect::<HashSet<_>>()
        .len()
}
