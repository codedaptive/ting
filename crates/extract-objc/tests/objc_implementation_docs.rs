// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::NodeKind;

#[test]
fn zit_implementation_comments_document_declarations_and_methods() {
    let source = "@interface Tests : NSObject\n/** The number of runs. */\n@property (nonatomic) int runs;\n@end\n\n@implementation Tests\n\n/** Flags the callbacks set. */\nstatic struct {\n    int calls;\n} g_callbackData;\n\n/** Runs it. */\n- (void)testIt {\n}\n\n// A helper.\nstatic void helper(void) {\n}\n\n/**\n * The shared instance.\n */\n+ (instancetype)shared {\n    return nil;\n}\n\n/** Synthesized. */\n@synthesize runs = _runs;\n\n- (void)undocumented {\n}\n@end\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/Tests.m", &source, &ObjcExtractor::default());
        for (kind, qualified, doc) in [
            (NodeKind::Property, "Tests::runs", Some("The number of runs.")),
            (NodeKind::Struct, "Tests::g_callbackData", Some("Flags the callbacks set.")),
            (NodeKind::Variable, "Tests::g_callbackData", Some("Flags the callbacks set.")),
            (NodeKind::Method, "Tests::testIt", Some("Runs it.")),
            (NodeKind::Function, "Tests::helper", Some("A helper.")),
            (NodeKind::Method, "Tests::shared", Some("The shared instance.")),
            (NodeKind::Method, "Tests::undocumented", None),
        ] {
            assert!(result.nodes.iter().any(|n| n.kind == kind && n.qualified_name == qualified && n.docstring.as_deref() == doc), "missing {kind:?} {qualified}: {:?}", result.nodes);
        }
    }
}

#[test]
fn zit_interface_property_and_implementation_methods_are_extracted() {
    let source = "@interface Tests : NSObject\n/** The number of runs. */\n@property (nonatomic) int runs;\n@end\n\n@implementation Tests\n/** Runs it. */\n- (void)testIt {\n}\n/** The shared instance. */\n+ (instancetype)shared {\n    return nil;\n}\n- (void)undocumented {\n}\n@end\n";
    let result = extract_tree_sitter("src/Tests.m", source, &ObjcExtractor::default());
    for (kind, name, start, end) in [(NodeKind::Property, "runs", 3, 3), (NodeKind::Method, "testIt", 8, 9), (NodeKind::Method, "shared", 11, 13), (NodeKind::Method, "undocumented", 14, 15)] {
        assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.start_line == start && n.end_line == end), "missing {kind:?} {name}: {:?}", result.nodes);
    }
}
