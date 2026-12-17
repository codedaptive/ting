// codechi:test zit
//! Sibling tests for `is_dart_type_name` (f2b04c92 languages/dart.ts:6-20) on native Dart parses.

use super::is_dart_type_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "class A { Foo f; Lib.Bar b; String s; num n; _Priv p; \
                      void m() { var x = new Qux(); var y = const Baz(); } }";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

fn type_name(text: &str) -> bool {
    let mut answer = None;
    with_syntax("dart", SOURCE, |root| {
        let node = find_text(root, "type_identifier", text).expect("the fixture writes the type");
        answer = Some(is_dart_type_name(node, &WalkSource::utf8(SOURCE)));
    });
    answer.expect("the fixture parsed")
}

// dart.ts:15 (`/^[_$]*[A-Z]/`): an UpperCamelCase declared type is a type a reference points at.
#[test]
fn an_upper_camel_case_declared_type_is_a_type_name() {
    assert!(type_name("Foo"));
}

// dart.ts:15: leading `_` (or `$`) before the capital still names a type.
#[test]
fn a_private_upper_camel_case_type_is_a_type_name() {
    assert!(type_name("_Priv"));
}

// dart.ts:15: a lowercase name is a built-in such as `num`, never a project type.
#[test]
fn a_lowercase_type_is_not_a_type_name() {
    assert!(!type_name("num"));
}

// dart.ts:15 (BUILTIN_TYPE_NAMES): a capitalized built-in such as `String` is not a project type.
#[test]
fn a_capitalized_builtin_is_not_a_type_name() {
    assert!(!type_name("String"));
}

// dart.ts:16: the import prefix of `Lib.Bar` names a library, while the type after the dot is a type.
#[test]
fn an_import_prefix_is_not_a_type_name_but_its_type_is() {
    assert!(!type_name("Lib"));
    assert!(type_name("Bar"));
}

// dart.ts:17-18: the class a `new` or `const` constructor call names is linked by the call, not here.
#[test]
fn a_constructed_class_is_not_a_type_name() {
    assert!(!type_name("Qux"));
    assert!(!type_name("Baz"));
}
