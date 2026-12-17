// codechi:test zit
// Fork 4fdda779: src/extraction/tree-sitter.ts:8523-8556.
use super::rust_scope_binding::rust_scope_binding;
use super::rust_type_binding::RustTypeBinding;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_declaration_precedes_use_even_when_use_appears_first() {
    let source = "use m::X; struct X;";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("rust").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let (_, binding) = rust_scope_binding(Some(tree.root_node()), &["X".into()], false, &WalkSource::utf8(source)).unwrap();
    assert!(matches!(binding, RustTypeBinding::Declaration(node) if node.kind() == "struct_item"));
}
