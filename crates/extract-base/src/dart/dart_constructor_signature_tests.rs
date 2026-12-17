// codechi:test zit
// Fork 4fdda779 languages/dart.ts:332-351: the constructor signature a node is or a method_signature wraps.
use super::dart_constructor_signature::dart_constructor_signature;
use super::parse_dart::{first_of_kind, parse};

#[test]
fn zut_a_factory_is_found_inside_its_method_signature() {
    let tree = parse("class A {\n  factory A.make() => A();\n}\n");
    let found = dart_constructor_signature(first_of_kind(tree.root_node(), "method_signature")).unwrap();
    assert_eq!(found.kind(), "factory_constructor_signature");
}

#[test]
fn zut_a_const_constructor_is_its_own_signature() {
    let tree = parse("class A {\n  const A.c();\n}\n");
    let ctor = first_of_kind(tree.root_node(), "constant_constructor_signature");
    assert_eq!(dart_constructor_signature(ctor), Some(ctor));
}

#[test]
fn zut_a_plain_method_has_none() {
    let tree = parse("class A {\n  void run() {}\n}\n");
    assert!(dart_constructor_signature(first_of_kind(tree.root_node(), "method_signature")).is_none());
}
