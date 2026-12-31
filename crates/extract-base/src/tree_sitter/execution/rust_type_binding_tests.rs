// codechi:test zit
// Fork 4fdda779: src/extraction/tree-sitter.ts:8523-8552.
use super::rust_scope_binding::rust_scope_binding;
use super::rust_type_binding::RustTypeBinding;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_use_binding_retains_the_aliased_path() {
    let source = "use m::X as Y;";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("rust").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let (_, binding) = rust_scope_binding(Some(tree.root_node()), &["Y".into()], false, &WalkSource::utf8(source)).unwrap();
    assert!(matches!(binding, RustTypeBinding::Use(path) if path == ["m", "X"]));
}
