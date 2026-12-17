// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn zit_typed_receiver_message_is_emitted_as_a_call() {
    let source = "@implementation RCTSurfaceRegistry {\n  NSMapTable<id, id> *_registry;\n}\n- (id)surfaceForRootTag:(id)rootTag\n{\n  return [_registry objectForKey:rootTag];\n}\n@end\n";
    let result = extract_tree_sitter("React/RCTSurfaceRegistry.m", source, &ObjcExtractor::default());
    let sender = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "surfaceForRootTag:").unwrap();
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == sender.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == "_registry.objectForKey:" && r.line == 6), "{:?}", result.unresolved_references);
}
