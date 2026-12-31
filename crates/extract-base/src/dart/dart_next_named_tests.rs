// codechi:test zit
// Fork 4fdda779 languages/dart.ts:158-163: the named sibling after a node, past comments.
use super::dart_next_named::dart_next_named;
use super::parse_dart::{first_of_kind, parse};

#[test]
fn zut_the_argument_part_after_a_commented_accessor_is_found() {
    let tree = parse("void f(box) {\n  box.grow /* by */ (3);\n}\n");
    let accessor = first_of_kind(tree.root_node(), "selector");
    let next = dart_next_named(accessor).unwrap();
    assert_eq!(next.kind(), "selector");
    assert_eq!(next.named_child(0).map(|c| c.kind()), Some("argument_part"));
}

#[test]
fn zut_the_last_sibling_has_none() {
    let tree = parse("void f(box) {\n  box.size;\n}\n");
    assert!(dart_next_named(first_of_kind(tree.root_node(), "selector")).is_none());
}
