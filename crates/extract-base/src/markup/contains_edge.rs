//! `contains_edge`: the `{ source, target, kind: 'contains' }` edge the fork's markup extractors write.

use ::shared_model::Edge;
use ::shared_model::EdgeKind;

/// A `contains` edge from `source` to `target`, with no line, column, metadata or provenance.
pub fn contains_edge(source: &str, target: &str) -> Edge {
    Edge {
        source: source.to_string(),
        target: target.to_string(),
        kind: EdgeKind::Contains,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}
