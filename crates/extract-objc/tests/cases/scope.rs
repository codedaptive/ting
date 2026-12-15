use crate::*;

#[test]
fn file_scope_declarators_and_const_kinds_are_extracted() {
    let source = "#import <Foundation/Foundation.h>\n\n/// The error domain.\nNSString *const SDWebImageErrorDomain = @\"SDWebImageErrorDomain\";\nstatic const NSInteger kMaxRetries = 3;\nstatic int counter = 0;\nint plain;\nstatic dispatch_queue_t queues[4];\nextern NSString *const SDExternDecl;\nstatic void (^gHandler)(void) = ^{ };\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/SDImageCache.m", &source, &ObjcExtractor);
        for (kind, name, signature) in [
            (NodeKind::Variable, "SDWebImageErrorDomain", Some("= @\"SDWebImageErrorDomain\"")),
            (NodeKind::Constant, "kMaxRetries", Some("= 3")),
            (NodeKind::Variable, "counter", Some("= 0")),
            (NodeKind::Variable, "plain", None),
            (NodeKind::Variable, "queues", None),
            (NodeKind::Variable, "SDExternDecl", None),
        ] {
            assert!(
                result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.signature.as_deref() == signature),
                "missing {kind:?} {name}: {:?}",
                result.nodes
            );
        }
        assert!(!result
            .nodes
            .iter()
            .any(|n| n.name == "gHandler" && matches!(n.kind, NodeKind::Variable | NodeKind::Constant)));
        let domain = result.nodes.iter().find(|n| n.name == "SDWebImageErrorDomain").unwrap();
        assert_eq!(domain.docstring.as_deref(), Some("The error domain."));
    }
}

#[test]
fn implementation_variable_belongs_to_class_but_method_local_is_not_global() {
    let source = "@implementation SDImageCache\nstatic NSString *const kKey = @\"key\";\n- (void)run\n{\n  int local = 1;\n  (void)local;\n}\n@end\n";
    let result = extract_tree_sitter("src/SDImageCache.m", source, &ObjcExtractor);
    let class = result.nodes.iter().find(|n| n.kind == NodeKind::Class && n.name == "SDImageCache").unwrap();
    let variable =
        result.nodes.iter().find(|n| n.kind == NodeKind::Variable && n.qualified_name == "SDImageCache::kKey").unwrap();
    assert_eq!(variable.signature.as_deref(), Some("= @\"key\""));
    assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == class.id && e.target == variable.id));
    assert!(!result.nodes.iter().any(|n| n.name == "local" && matches!(n.kind, NodeKind::Variable | NodeKind::Constant)));
}

#[test]
fn implementation_comments_document_declarations_and_methods() {
    let source = "@interface Tests : NSObject\n/** The number of runs. */\n@property (nonatomic) int runs;\n@end\n\n@implementation Tests\n\n/** Flags the callbacks set. */\nstatic struct {\n    int calls;\n} g_callbackData;\n\n/** Runs it. */\n- (void)testIt {\n}\n\n// A helper.\nstatic void helper(void) {\n}\n\n/**\n * The shared instance.\n */\n+ (instancetype)shared {\n    return nil;\n}\n\n/** Synthesized. */\n@synthesize runs = _runs;\n\n- (void)undocumented {\n}\n@end\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/Tests.m", &source, &ObjcExtractor);
        for (kind, qualified, doc) in [
            (NodeKind::Property, "Tests::runs", Some("The number of runs.")),
            (NodeKind::Struct, "Tests::g_callbackData", Some("Flags the callbacks set.")),
            (NodeKind::Variable, "Tests::g_callbackData", Some("Flags the callbacks set.")),
            (NodeKind::Method, "Tests::testIt", Some("Runs it.")),
            (NodeKind::Function, "Tests::helper", Some("A helper.")),
            (NodeKind::Method, "Tests::shared", Some("The shared instance.")),
            (NodeKind::Method, "Tests::undocumented", None),
        ] {
            assert!(
                result
                    .nodes
                    .iter()
                    .any(|n| n.kind == kind && n.qualified_name == qualified && n.docstring.as_deref() == doc),
                "missing {kind:?} {qualified}: {:?}",
                result.nodes
            );
        }
    }
}
