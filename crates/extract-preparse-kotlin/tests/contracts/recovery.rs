use extract_base::tree_sitter::LanguageHooks;
use extract_preparse_kotlin::KotlinExtractor;

#[test]
fn a_misparsed_nested_interface_still_has_a_body() {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&kernel::langs::grammar_for("kotlin").unwrap()).unwrap();
    let source = "class A {\n  fun interface F { fun x() }\n  fun a() {}\n}\n";
    let tree = parser.parse(source, None).unwrap();
    let mut pending = vec![tree.root_node()];
    while let Some(node) = pending.pop() {
        if node.kind() == "function_declaration" && node.named_children(&mut node.walk()).any(|c| c.is_error()) {
            let body = KotlinExtractor.resolve_body(node, "body").unwrap();
            assert!(body.is_error());
            assert_eq!(body.child(0).unwrap().kind(), "{");
            return;
        }
        pending.extend(node.named_children(&mut node.walk()));
    }
    panic!("the fixture no longer produces the misparsed declaration");
}
