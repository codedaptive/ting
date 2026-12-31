// codechi:test zit
//! Recovery U2, dispatch sweep: the pinned callable rungs (f2b04c92 tree-sitter.ts:1666-1749). A function type is a
//! method only inside a class-like owner when the method types list it too; a TS/JS bodiless signature outside a type
//! mints no method; a method type classified as a property walks its value under the property.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

const PY_CLASS: &str = "class A:\n    def m(self):\n        pass\n";

fn python(methods: &'static [&'static str]) -> Native {
    let mut native = Native::new("python", Language::Python);
    native.functions = &["function_definition"];
    native.methods = methods;
    native.classes = &["class_definition"];
    native
}

// Guard (tree-sitter.ts:1668-1672): a function type the method types also list is a Method inside a class.
#[test]
fn guard_recovery_u2_a_function_type_listed_as_a_method_is_a_method_inside_a_class() {
    let result = extract_checked("src/a.py", PY_CLASS, &python(&["function_definition"]));
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Method]);
}

// Guard (tree-sitter.ts:1673-1676): a function type the method types do not list stays a Function inside a class.
#[test]
fn guard_recovery_u2_a_function_type_not_listed_as_a_method_is_a_function_inside_a_class() {
    let result = extract_checked("src/a.py", PY_CLASS, &python(&[]));
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Function]);
}

// Guard (tree-sitter.ts:1669, 1673-1676): outside a class-like owner the same mapping is a Function.
#[test]
fn guard_recovery_u2_a_function_type_listed_as_a_method_is_a_function_at_file_scope() {
    let result = extract_checked("src/a.py", "def m():\n    pass\n", &python(&["function_definition"]));
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Function]);
}

// Guard (tree-sitter.ts:1711-1715): a TS method signature outside a type (in an object type literal) mints no method.
#[test]
fn guard_recovery_u2_a_typescript_method_signature_outside_a_type_is_not_a_method() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.methods = &["method_signature"];
    let result = extract_checked("src/test.ts", "type T = { m(): void };", &native);
    assert!(kinds_named(&result, "m").is_empty());
}

struct FieldsAreProperties;
impl LanguageHooks for FieldsAreProperties {
    fn classify_method(&self, node: Node) -> Option<NodeKind> {
        Some(if node.kind() == "public_field_definition" { NodeKind::Property } else { NodeKind::Method })
    }
}

// Guard (tree-sitter.ts:1725-1736): a method type classified as a property walks its value with the property on the
// stack, so the initializer's call is the property's, not the class's.
#[test]
fn guard_recovery_u2_a_method_classified_property_owns_the_calls_of_its_value() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class_declaration"];
    native.methods = &["public_field_definition"];
    native.hooks = Box::new(FieldsAreProperties);
    let result = extract_checked("src/test.ts", "class A { x = make(); }", &native);
    assert_eq!(
        (refs_from(&result, "x", EdgeKind::Calls), refs_from(&result, "A", EdgeKind::Calls)),
        (vec!["make"], vec![])
    );
}
