use crate::*;

#[test]
fn message_references_belong_to_the_sending_method() {
    let source = "@implementation SDCache\n- (void)storeWithCompletion:(id)completionBlock image:(id)image {\n    [super prepare];\n    [self helper];\n    FMResultSet *rs = [self query];\n    while ([rs next]) {}\n    if ([image respondsToSelector:@selector(copy)]) {}\n    completionBlock();\n}\n@end\n";
    let result = extract_tree_sitter("Core/SDCache.m", source, &ObjcExtractor);
    let sender = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "storeWithCompletion:image:").unwrap();
    for (name, line) in [
        ("prepare", 3),
        ("helper", 4),
        ("query", 5),
        ("rs.next", 6),
        ("image.respondsToSelector:", 7),
        ("completionBlock", 8),
    ] {
        assert!(
            result.unresolved_references.iter().any(|r| r.from_node_id == sender.id
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
                && r.reference_name == name
                && r.line == line),
            "missing {name}: {:?}",
            result.unresolved_references
        );
    }
}

#[test]
fn typed_receiver_message_is_emitted_as_a_call() {
    let source = "@implementation RCTSurfaceRegistry {\n  NSMapTable<id, id> *_registry;\n}\n- (id)surfaceForRootTag:(id)rootTag\n{\n  return [_registry objectForKey:rootTag];\n}\n@end\n";
    let result = extract_tree_sitter("React/RCTSurfaceRegistry.m", source, &ObjcExtractor);
    let sender = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "surfaceForRootTag:").unwrap();
    assert!(
        result.unresolved_references.iter().any(|r| r.from_node_id == sender.id
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
            && r.reference_name == "_registry.objectForKey:"
            && r.line == 6),
        "{:?}",
        result.unresolved_references
    );
}

#[test]
fn message_calls_preserve_all_selector_keywords() {
    let source = "@implementation Widget\n- (void)run {\n  [obj a:1 b:2];\n  [c reset];\n  [c storeImage:k];\n}\n@end\n";
    let result = extract_tree_sitter("Widget.m", source, &ObjcExtractor);
    for (name, line) in [("obj.a:b:", 3), ("c.reset", 4), ("c.storeImage:", 5)] {
        assert!(
            result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
                && r.reference_name == name
                && r.line == line),
            "missing call {name}: {:?}",
            result.unresolved_references
        );
    }
}

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
const REFERENCES: ReferenceKind = ReferenceKind::Edge(EdgeKind::References);

fn method_refs(body: &str) -> Vec<(ReferenceKind, String, u32)> {
    let source = format!("@implementation W\n- (void)run {{\n{body}}}\n@end\n");
    let result = extract_tree_sitter("W.m", &source, &ObjcExtractor);
    result.unresolved_references.into_iter().map(|r| (r.reference_kind, r.reference_name, r.line)).collect()
}

#[test]
fn a_class_receiver_is_also_referenced() {
    let refs = method_refs("  [SDImageCache sharedCache];\n");
    assert_eq!(refs, [(REFERENCES, "SDImageCache".into(), 3), (CALLS, "SDImageCache.sharedCache".into(), 3)]);
}

#[test]
fn a_class_factory_chain_encodes_the_inner_selector() {
    let refs = method_refs("  [[Foo create] doIt];\n");
    assert!(refs.contains(&(CALLS, "Foo.create().doIt".into(), 3)), "{refs:?}");
    assert!(refs.contains(&(CALLS, "Foo.create".into(), 3)), "{refs:?}");
}

#[test]
fn other_chains_stay_bare() {
    let refs = method_refs("  [[obj foo] bar];\n  [[Foo create] setX:1];\n");
    assert!(refs.contains(&(CALLS, "bar".into(), 3)), "{refs:?}");
    assert!(refs.contains(&(CALLS, "setX:".into(), 4)), "{refs:?}");
}
