// codechi:test zut
//! Fork c-cpp.ts:5-33 at 4fdda779, cDeclaratorIdentifier.

use super::c_declarator_identifier::c_declarator_identifier;

#[test]
fn unwraps_variable_declarators_but_not_function_declarators() {
    let source = "int x; int *p; int a[2]; int (paren); int initialized = 1; int f(void); int (*callback)(int);";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    // `(paren)`: tree-sitter-c's parenthesized_declarator has no `declarator` field (the fork's wasm grammar gives
    // childForFieldName('declarator') null for it), so the fork's walk stops there and names nothing.
    for (index, expected) in [Some("x"), Some("p"), Some("a"), None, Some("initialized"), None, None].into_iter().enumerate() {
        let declaration = root.named_child(index).unwrap();
        let declarator = declaration.child_by_field_name("declarator").unwrap();
        assert_eq!(c_declarator_identifier(declarator).map(|n| &source[n.byte_range()]), expected);
    }
    assert!(c_declarator_identifier(root).is_none());
}
