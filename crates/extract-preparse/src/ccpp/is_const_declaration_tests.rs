// codechi:test rit
//! Fork c-cpp.ts:35-44 at 4fdda779, isConstDeclaration.

use super::is_const_declaration::is_const_declaration;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn only_direct_const_qualifiers_make_a_declaration_constant() {
    let source = "const int a = 1; static const int b = 2; int c; char *const p = 0; volatile int d;";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    for (index, expected) in [true, true, false, false, false].into_iter().enumerate() {
        let declaration = root.named_child(index).unwrap();
        assert_eq!(is_const_declaration(declaration, &WalkSource::utf8(source)), expected, "{}", &source[declaration.byte_range()]);
    }
}
