// codechi:test zut
//! Fork c-cpp.ts:228-258 at 4fdda779, findDeclaratorQualifiedId.

use super::find_declarator_qualified_id::find_declarator_qualified_id;

#[test]
fn finds_the_function_name_not_qualified_parameter_or_return_types() {
    let source = "void Foo::bar(int x) {} auto free_function(const std::string& x) -> std::string {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    let first = root.named_child(0).unwrap().child_by_field_name("declarator").unwrap();
    let second = root.named_child(1).unwrap().child_by_field_name("declarator").unwrap();
    assert_eq!(find_declarator_qualified_id(first).map(|n| &source[n.byte_range()]), Some("Foo::bar"));
    assert!(find_declarator_qualified_id(second).is_none());
}
