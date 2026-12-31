// codechi:test zit
// Fork 4fdda779 languages/dart.ts:395-415: the declared return type's bare name, or a constructor's class.
use super::dart_return_type::dart_return_type;
use super::parse_dart::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

fn return_type_of(source: &str, kind: &str) -> Option<String> {
    let tree = parse(source);
    dart_return_type(first_of_kind(tree.root_node(), kind), &WalkSource::utf8(source))
}

#[test]
fn zut_a_function_returns_its_declared_type() {
    assert_eq!(return_type_of("Bar makeBar() => Bar();\n", "function_signature").as_deref(), Some("Bar"));
}

#[test]
fn zut_a_generic_return_type_is_its_container() {
    assert_eq!(return_type_of("List<Foo> all() => [];\n", "function_signature").as_deref(), Some("List"));
}

#[test]
fn zut_a_method_returns_its_inner_signature_type() {
    assert_eq!(return_type_of("class A {\n  Bar make() => Bar();\n}\n", "method_signature").as_deref(), Some("Bar"));
}

#[test]
fn zut_a_named_constructor_returns_its_class() {
    assert_eq!(return_type_of("class Foo {\n  Foo._();\n}\n", "constructor_signature").as_deref(), Some("Foo"));
}

#[test]
fn zut_void_is_no_type_name() {
    assert_eq!(return_type_of("void run() {}\n", "function_signature"), None);
}
