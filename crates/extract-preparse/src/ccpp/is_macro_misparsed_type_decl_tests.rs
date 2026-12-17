// codechi:test zut
//! Fork c-cpp.ts:631-666 at 4fdda779, isMacroMisparsedTypeDecl.

use super::is_macro_misparsed_type_decl::is_macro_misparsed_type_decl;

#[test]
fn misparsed_macro_annotated_classes_are_distinguished_from_functions() {
    let source = "class MACRO Name { int x; }; int normal() { return 0; } struct Plain { int x; };";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("cpp").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    assert!(is_macro_misparsed_type_decl(root.named_child(0).unwrap()));
    assert!(!is_macro_misparsed_type_decl(root.named_child(1).unwrap()));
    assert!(!is_macro_misparsed_type_decl(root.named_child(2).unwrap()));
    assert!(!is_macro_misparsed_type_decl(root));
}
