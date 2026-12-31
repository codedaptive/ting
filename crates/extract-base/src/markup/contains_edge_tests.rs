// codechi:test zut
use super::contains_edge;
use ::shared::EdgeKind;

#[test]
fn is_a_bare_contains_edge() {
    let edge = contains_edge("file:a.vue", "component:1");
    assert_eq!((edge.source.as_str(), edge.target.as_str(), edge.kind), ("file:a.vue", "component:1", EdgeKind::Contains));
    assert_eq!((edge.line, edge.column, edge.metadata, edge.provenance), (None, None, None, None));
}
