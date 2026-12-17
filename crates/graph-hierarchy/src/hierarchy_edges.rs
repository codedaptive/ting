//! The batched edge read of one hierarchy level, and the entry an edge makes.

use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::Provenance;
use graph_reader::GraphReader;

use super::hierarchy_edge_kinds::HIERARCHY_EDGE_KINDS;
use super::hierarchy_entry::HierarchyEntry;
use super::hierarchy_relation::HierarchyRelation;

/// Which way a level is read: up to supertypes or down to subtypes.
#[derive(Clone, Copy)]
pub(super) enum Way {
    Up,
    Down,
}

/// One batched read for the whole frontier: its `extends`/`implements` edges out (`Up`) or in (`Down`). The
/// kind filter is applied again so an entry's relation can never be a third value.
pub(super) fn hierarchy_edges(reader: &dyn GraphReader, ids: &[String], way: Way) -> Vec<Edge> {
    let edges = match way {
        Way::Up => reader.outgoing_edges_from(ids, &HIERARCHY_EDGE_KINDS),
        Way::Down => reader.incoming_edges_to(ids, &HIERARCHY_EDGE_KINDS),
    };
    edges
        .into_iter()
        .filter(|e| HIERARCHY_EDGE_KINDS.contains(&e.kind))
        .collect()
}

/// The entry `edge` puts `node` in, hanging off `parent_id`.
pub(super) fn to_entry(node: Node, depth: u32, parent_id: &str, edge: Edge) -> HierarchyEntry {
    HierarchyEntry {
        node,
        depth,
        parent_id: parent_id.to_string(),
        relation: relation_of(edge.kind),
        synthesized: edge.provenance == Some(Provenance::Heuristic),
        edge,
        hidden_subtypes: 0,
    }
}

/// `implements` for an `implements` edge, else `extends`.
pub(super) fn relation_of(kind: EdgeKind) -> HierarchyRelation {
    if kind == EdgeKind::Implements {
        HierarchyRelation::Implements
    } else {
        HierarchyRelation::Extends
    }
}
