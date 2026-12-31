// codechi:test rit
use extract_base::tree_sitter::extract_tree_sitter;
use extract_objc::objc::ObjcExtractor;
use shared::{EdgeKind, NodeKind};

#[test]
fn zit_file_scope_declarators_and_const_kinds_are_extracted() {
    let source = "#import <Foundation/Foundation.h>\n\n/// The error domain.\nNSString *const SDWebImageErrorDomain = @\"SDWebImageErrorDomain\";\nstatic const NSInteger kMaxRetries = 3;\nstatic int counter = 0;\nint plain;\nstatic dispatch_queue_t queues[4];\nextern NSString *const SDExternDecl;\nstatic void (^gHandler)(void) = ^{ };\n";
    for source in [source.to_string(), source.replace('\n', "\r\n")] {
        let result = extract_tree_sitter("src/SDImageCache.m", &source, &ObjcExtractor::default());
        for (kind, name, signature) in [
            (NodeKind::Variable, "SDWebImageErrorDomain", Some("= @\"SDWebImageErrorDomain\"")),
            (NodeKind::Constant, "kMaxRetries", Some("= 3")),
            (NodeKind::Variable, "counter", Some("= 0")),
            (NodeKind::Variable, "plain", None),
            (NodeKind::Variable, "queues", None),
            (NodeKind::Variable, "SDExternDecl", None),
        ] {
            assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.signature.as_deref() == signature), "missing {kind:?} {name}: {:?}", result.nodes);
        }
        assert!(!result.nodes.iter().any(|n| n.name == "gHandler" && matches!(n.kind, NodeKind::Variable | NodeKind::Constant)));
        let domain = result.nodes.iter().find(|n| n.name == "SDWebImageErrorDomain").unwrap();
        assert_eq!(domain.docstring.as_deref(), Some("The error domain."));
    }
}

#[test]
fn zit_implementation_variable_belongs_to_class_but_method_local_is_not_global() {
    let source = "@implementation SDImageCache\nstatic NSString *const kKey = @\"key\";\n- (void)run\n{\n  int local = 1;\n  (void)local;\n}\n@end\n";
    let result = extract_tree_sitter("src/SDImageCache.m", source, &ObjcExtractor::default());
    let class = result.nodes.iter().find(|n| n.kind == NodeKind::Class && n.name == "SDImageCache").unwrap();
    let variable = result.nodes.iter().find(|n| n.kind == NodeKind::Variable && n.qualified_name == "SDImageCache::kKey").unwrap();
    assert_eq!(variable.signature.as_deref(), Some("= @\"key\""));
    assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == class.id && e.target == variable.id));
    assert!(!result.nodes.iter().any(|n| n.name == "local" && matches!(n.kind, NodeKind::Variable | NodeKind::Constant)));
}
