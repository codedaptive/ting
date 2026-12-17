//! `is_go_embedding`: whether a supertype edge out of a Go type is one of its embeddings (fork 4fdda779,
//! callback-synthesizer.ts:869-879, `isGoEmbedding`).

use ::shared_model::{Edge, NodeKind, Provenance};

/// Whether the edge is an embedding: declared, never synthesized (a `Heuristic` edge is go-implements' own), into a
/// node `kind_of` knows, and out of an interface only into an interface. `kind_of` answers the kind of a Go struct,
/// interface or defined type by node id, and `None` for anything else.
pub fn is_go_embedding(edge: &Edge, kind_of: &dyn Fn(&str) -> Option<NodeKind>) -> bool {
    if edge.provenance == Some(Provenance::Heuristic) {
        return false;
    }
    let to = kind_of(&edge.target);
    to.is_some() && (kind_of(&edge.source) != Some(NodeKind::Interface) || to == Some(NodeKind::Interface))
}
