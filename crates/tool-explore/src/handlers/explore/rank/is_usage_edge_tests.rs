// codechi:test zut
use super::*;
use ::shared::EdgeKind;
#[test]
fn containment_and_imports_do_not_count_as_declaration_usage() {
    assert!(!is_usage_edge(EdgeKind::Contains));
    assert!(!is_usage_edge(EdgeKind::Imports));
    assert!(is_usage_edge(EdgeKind::Calls));
    assert!(is_usage_edge(EdgeKind::TypeOf));
}
