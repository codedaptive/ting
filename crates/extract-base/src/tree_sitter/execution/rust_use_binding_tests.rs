// codechi:test zit
// Fork 4fdda779: src/extraction/tree-sitter.ts:8464-8493.
use super::rust_use_binding::rust_use_binding;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_explicit_group_alias_and_self_leaf_bind_but_wildcard_does_not() {
    let source = "use a::{self, X, nested::Y as Z, *};";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("rust").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let argument = tree.root_node().named_child(0).unwrap().child_by_field_name("argument").unwrap();
    for (name, expected) in [("a", Some(vec!["a"])), ("X", Some(vec!["a", "X"])),
        ("Z", Some(vec!["a", "nested", "Y"])), ("Y", None), ("Missing", None)] {
        assert_eq!(rust_use_binding(argument, name, &WalkSource::utf8(source)), expected.map(|v| v.into_iter().map(str::to_string).collect()), "{name}");
    }
}
