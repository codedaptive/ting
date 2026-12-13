//! A route's outgoing reference retains the route registration's source site.

use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::ReferenceKind;

pub fn source_site(route: &Node, name: String, kind: EdgeKind) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: route.id.clone(),
        reference_name: name,
        reference_kind: ReferenceKind::Edge(kind),
        line: route.start_line,
        column: 0,
        file_path: route.file_path.clone(),
        language: route.language,
        candidates: None,
        row_id: None,
        name_tail: None,
    }
}
