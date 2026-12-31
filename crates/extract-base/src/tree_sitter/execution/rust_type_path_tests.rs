// codechi:test zit
// Fork 4fdda779: src/extraction/tree-sitter.ts:8451-8463.
use super::rust_type_path::rust_type_path;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_path_preserves_absolute_marker_and_unwraps_generics_and_references() {
    for (written, expected) in [("m::X<T>", vec!["m", "X"]), ("&m::X", vec!["m", "X"]),
        ("::m::X", vec!["::", "m", "X"]), ("(A, B)", vec![])] {
        let source = format!("impl T for {written} {{}}");
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&::kernel::langs::grammar_for("rust").unwrap()).unwrap();
        let tree = parser.parse(&source, None).unwrap();
        let item = tree.root_node().named_child(0).unwrap();
        assert_eq!(rust_type_path(item.child_by_field_name("type"), &WalkSource::utf8(&source)), expected, "{written}");
    }
}
