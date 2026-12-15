use extract_base::tree_sitter::WalkSource;
use extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks};
use extract_objc::ObjcExtractor;

/// Parses `source` and hands `f` the first named node of `kind` in pre-order.
fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&ObjcExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            return f(node);
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    panic!("no {kind} in {source}")
}

#[test]
fn method_declarations_are_named_by_selector() {
    let source = "@protocol P\n- (void)load:(id)a from:(id)b;\n@end\n";
    assert_eq!(
        with_first(source, "method_declaration", |n| ObjcExtractor.resolve_name(n, &WalkSource::utf8(source))).as_deref(),
        Some("load:from:")
    );
}

#[test]
fn other_nodes_have_no_selector() {
    let source = "int f(void) { return 0; }\n";
    assert_eq!(with_first(source, "function_definition", |n| ObjcExtractor.resolve_name(n, &WalkSource::utf8(source))), None);
}

#[test]
fn declarations_are_read_and_functions_are_not() {
    let source = "@interface A\n- (NSString *)title;\n@end\nNSString *f(void) { return 0; }\n";
    assert_eq!(
        with_first(source, "method_declaration", |n| ObjcExtractor.return_type(n, &WalkSource::utf8(source))).as_deref(),
        Some("NSString")
    );
    assert_eq!(with_first(source, "function_definition", |n| ObjcExtractor.return_type(n, &WalkSource::utf8(source))), None);
}
