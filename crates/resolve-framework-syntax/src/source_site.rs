//! A route's outgoing reference retains the route registration's source site.

use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Node;
use shared_model::ReferenceKind;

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
