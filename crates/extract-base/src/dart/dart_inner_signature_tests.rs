// codechi:test zit
// Fork 4fdda779 languages/dart.ts:308-320: a method_signature is unwrapped to its function or getter signature.
use super::dart_inner_signature::dart_inner_signature;
use super::parse_dart::{first_of_kind, parse};

#[test]
fn zut_a_method_is_unwrapped_to_its_function_signature() {
    let tree = parse("class A {\n  void run() {}\n}\n");
    assert_eq!(dart_inner_signature(first_of_kind(tree.root_node(), "method_signature")).kind(), "function_signature");
}

#[test]
fn zut_a_getter_is_unwrapped_to_its_getter_signature() {
    let tree = parse("class A {\n  int get size => 1;\n}\n");
    assert_eq!(dart_inner_signature(first_of_kind(tree.root_node(), "method_signature")).kind(), "getter_signature");
}

#[test]
fn zut_a_factory_wrapper_and_a_top_level_function_are_their_own_signature() {
    let tree = parse("class A {\n  factory A.make() => A();\n}\nvoid f() {}\n");
    let factory = first_of_kind(tree.root_node(), "method_signature");
    assert_eq!(dart_inner_signature(factory), factory);
    let function = first_of_kind(tree.root_node(), "function_signature");
    assert_eq!(dart_inner_signature(function), function);
}
