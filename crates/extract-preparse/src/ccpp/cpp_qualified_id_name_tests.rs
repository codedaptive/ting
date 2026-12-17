// codechi:test zut
//! Fork c-cpp.ts:379-389 at 4fdda779, cppQualifiedIdName.

use super::cpp_qualified_id_name::cpp_qualified_id_name;

#[test]
fn qualified_name_follows_scopes_to_the_terminal_name() {
    let source = "void ns::Foo::bar() {} void plain() {}";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    for (index, expected) in [(0, "bar"), (1, "plain")] {
        let decl = root.named_child(index).unwrap().child_by_field_name("declarator").unwrap();
        let name = decl.child_by_field_name("declarator").unwrap();
        assert_eq!(cpp_qualified_id_name(name).map(|n| &source[n.byte_range()]), Some(expected));
    }
}
