// codechi:test zit
// Fork 4fdda779 languages/dart.ts:128-140: a top-level variable's or a field's entry, never a local's.
use super::is_dart_field_or_top_level_entry::is_dart_field_or_top_level_entry;
use super::parse_dart::{first_of_kind, parse};

fn entry(source: &str) -> bool {
    let tree = parse(source);
    is_dart_field_or_top_level_entry(first_of_kind(tree.root_node(), "initialized_identifier"))
}

#[test]
fn zut_a_top_level_variable_is_an_entry() {
    assert!(entry("var cache = load();\n"));
}

#[test]
fn zut_a_class_field_is_an_entry() {
    assert!(entry("class A {\n  var cache = load();\n}\n"));
}

#[test]
fn zut_a_local_variable_is_not() {
    assert!(!entry("void f() {\n  for (var i = 0, j = n(); i < j; i++) {}\n}\n"));
}
