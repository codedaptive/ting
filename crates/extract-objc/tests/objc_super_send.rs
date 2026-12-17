// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn zit_super_send_is_a_call_from_the_enclosing_method() {
    let source = "#import \"Child.h\"\n@implementation Child\n- (instancetype)init {\n    self = [super init];\n    return self;\n}\n@end\n";
    let result = extract_tree_sitter("Child.m", source, &ObjcExtractor::default());
    let method = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "init").unwrap();
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == method.id && r.reference_name == "init" && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.line == 4), "{:?}", result.unresolved_references);
}
