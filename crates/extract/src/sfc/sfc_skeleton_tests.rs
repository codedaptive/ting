// codechi:test zut
use super::sfc_skeleton;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_file_holding_its_component() {
    let (result, id) = sfc_skeleton("src/Static.vue", b"<template>\n</template>\n", Language::Vue, "vue", 1);
    let kinds: Vec<NodeKind> = result.nodes.iter().map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::File, NodeKind::Component]);
    assert_eq!((result.nodes[1].name.as_str(), result.nodes[1].id.as_str()), ("Static", id.as_str()));
    assert_eq!(result.edges.len(), 1);
    let edge = &result.edges[0];
    assert_eq!((edge.source.as_str(), edge.target.as_str(), edge.kind), ("file:src/Static.vue", id.as_str(), EdgeKind::Contains));
    assert!(result.unresolved_references.is_empty() && result.errors.is_empty());
}
