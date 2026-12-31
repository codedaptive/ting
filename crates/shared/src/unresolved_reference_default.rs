use super::edge_kind::EdgeKind;
use super::reference_kind::ReferenceKind;
use super::unresolved_reference::UnresolvedReference;

impl Default for UnresolvedReference {
    fn default() -> Self {
        Self {
            from_node_id: String::new(),
            reference_name: String::new(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 0,
            column: 0,
            file_path: None,
            language: None,
            candidates: None,
            row_id: None,
        }
    }
}
