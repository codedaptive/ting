// codechi:test zut
//! Fork c-cpp.ts:189-205 and __tests__/c-cpp-declaration-types.test.ts at 4fdda779.

use super::defining_declaration::defining_declaration;

#[test]
fn definition_in_a_variable_declaration_has_a_defining_declaration() {
    let source = "struct Foo { int x; } foo; struct Forward *p; typedef struct Tag { int x; } Tag; int value;";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    for (index, expected) in [true, false, false, false].into_iter().enumerate() {
        let declaration = root.named_child(index).unwrap();
        let ty = declaration.child_by_field_name("type").unwrap();
        assert_eq!(defining_declaration(ty).is_some(), expected);
    }
}
