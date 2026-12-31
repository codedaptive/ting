// codechi:test zit
// Fork 4fdda779 languages/dart.ts:353-367: the nearest enclosing class-like declaration's name.
use super::dart_enclosing_type_name::dart_enclosing_type_name;
use super::parse_dart::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

// dart.ts:362 reads the `name` field of the nearest type and stops there: a mixin_declaration has no such field.
#[test]
fn zut_a_member_of_a_mixin_has_none() {
    let source = "mixin Logger {\n  void log() {}\n}\n";
    let tree = parse(source);
    assert_eq!(dart_enclosing_type_name(first_of_kind(tree.root_node(), "method_signature"), WalkSource::utf8(source)), None);
}

#[test]
fn zut_a_member_of_a_class_is_enclosed_by_the_class() {
    let source = "class Box {\n  Box.empty();\n}\n";
    let tree = parse(source);
    assert_eq!(dart_enclosing_type_name(first_of_kind(tree.root_node(), "constructor_signature"), WalkSource::utf8(source)), Some("Box"));
}

#[test]
fn zut_a_top_level_function_has_none() {
    let source = "void f() {}\n";
    let tree = parse(source);
    assert_eq!(dart_enclosing_type_name(first_of_kind(tree.root_node(), "function_signature"), WalkSource::utf8(source)), None);
}
