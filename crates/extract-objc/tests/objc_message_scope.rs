// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn zit_message_references_belong_to_the_sending_method() {
    let source = "@implementation SDCache\n- (void)storeWithCompletion:(id)completionBlock image:(id)image {\n    [super prepare];\n    [self helper];\n    FMResultSet *rs = [self query];\n    while ([rs next]) {}\n    if ([image respondsToSelector:@selector(copy)]) {}\n    completionBlock();\n}\n@end\n";
    let result = extract_tree_sitter("Core/SDCache.m", source, &ObjcExtractor::default());
    let sender = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "storeWithCompletion:image:").unwrap();
    for (name, line) in [("prepare", 3), ("helper", 4), ("query", 5), ("rs.next", 6), ("image.respondsToSelector:", 7), ("completionBlock", 8)] {
        assert!(result.unresolved_references.iter().any(|r| r.from_node_id == sender.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == name && r.line == line), "missing {name}: {:?}", result.unresolved_references);
    }
}
