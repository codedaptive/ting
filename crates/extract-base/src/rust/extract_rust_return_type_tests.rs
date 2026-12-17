// codechi:test zit
// Fork 4fdda779: src/extraction/languages/rust.ts:5-35.
use super::extract_rust_return_type::extract_rust_return_type;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_return_types_normalize_names_and_exclude_non_named_types() {
    for (ty, expected) in [("Self", Some("self")), ("&Foo", Some("Foo")),
        ("pkg::Foo<T>", Some("Foo")), ("u32", None), ("()", None), ("(A, B)", None)] {
        let source = format!("fn f() -> {ty} {{ loop {{}} }}");
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&::kernel::langs::grammar_for("rust").unwrap()).unwrap();
        let tree = parser.parse(&source, None).unwrap();
        assert_eq!(extract_rust_return_type(tree.root_node().named_child(0).unwrap(), &WalkSource::utf8(&source)).as_deref(), expected, "{ty}");
    }
}
