// codechi:test zit
// Fork 4fdda779 languages/dart.ts:369-393: a constructor's class and constructor names, validated by the class.
use super::dart_ctor_info::dart_ctor_info;
use super::parse_dart::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

#[test]
fn zut_a_named_factory_names_its_class_and_constructor() {
    let source = "class Foo {\n  factory Foo.create() => Foo._();\n}\n";
    let tree = parse(source);
    assert_eq!(dart_ctor_info(first_of_kind(tree.root_node(), "method_signature"), WalkSource::utf8(source)), Some(("Foo", "create")));
}

#[test]
fn zut_an_unnamed_constructor_is_named_as_its_class() {
    let source = "class Foo {\n  Foo(this.x);\n}\n";
    let tree = parse(source);
    assert_eq!(dart_ctor_info(first_of_kind(tree.root_node(), "constructor_signature"), WalkSource::utf8(source)), Some(("Foo", "Foo")));
}

#[test]
fn zut_a_redirect_target_is_not_the_constructor_name() {
    let source = "class Foo {\n  const factory Foo() = _Impl.named;\n}\n";
    let tree = parse(source);
    let ctor = first_of_kind(tree.root_node(), "redirecting_factory_constructor_signature");
    assert_eq!(dart_ctor_info(ctor, WalkSource::utf8(source)), Some(("Foo", "Foo")));
}

#[test]
fn zut_a_signature_not_naming_the_enclosing_class_is_no_constructor() {
    let source = "class Action {\n  reduce(this.x);\n}\n";
    let tree = parse(source);
    assert_eq!(dart_ctor_info(first_of_kind(tree.root_node(), "constructor_signature"), WalkSource::utf8(source)), None);
}
