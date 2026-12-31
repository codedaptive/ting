// codechi:test zit
//! `commonjs_export_name` on native JavaScript and Python parses (f2b04c92 tree-sitter.ts:7336-7364).

use super::commonjs_export_name::commonjs_export_name;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::Language;
use crate::tree_sitter::WalkSource;

/// The export name for the first `assignment` of `kind` when `value_kind` (or its right-hand side) is the value.
fn export_name(grammar: &str, language: Language, assignment: &str, value_kind: Option<&str>, source: &str) -> Option<String> {
    let mut name = None;
    with_syntax(grammar, source, |root| {
        let assignment = find(root, assignment).expect("assignment");
        let value = match value_kind {
            Some(kind) => find(assignment, kind).expect("value"),
            None => assignment.child_by_field_name("right").expect("right"),
        };
        name = commonjs_export_name(assignment, value, &WalkSource::utf8(source), language);
    });
    name
}

// Pinned (tree-sitter.ts:7361-7363): `exports.NAME = fn` and `module.exports.NAME = fn` bind NAME.
#[test]
fn exports_member_assignment_binds_its_property() {
    let js = |source: &str| export_name("javascript", Language::Javascript, "assignment_expression", None, source);
    assert_eq!(js("exports.run = function () {};").as_deref(), Some("run"));
    assert_eq!(js("module.exports.stop = () => {};").as_deref(), Some("stop"));
}

// Pinned (tree-sitter.ts:7360): `exports["NAME"] = fn` names the quoted identifier.
#[test]
fn exports_subscript_assignment_binds_the_quoted_name() {
    let name = export_name("javascript", Language::Javascript, "assignment_expression", None, "exports[\"run\"] = function () {};");
    assert_eq!(name.as_deref(), Some("run"));
}

// Pinned (tree-sitter.ts:7356-7359): an object other than `exports` / `module.exports` binds nothing.
#[test]
fn assignment_to_another_object_binds_nothing() {
    let name = export_name("javascript", Language::Javascript, "assignment_expression", None, "other.run = function () {};");
    assert_eq!(name, None);
}

// Pinned (tree-sitter.ts:7353): the function must be the whole right-hand side, not a wrapped argument.
#[test]
fn wrapped_function_is_not_the_exported_value() {
    let source = "exports.run = wrap(function () {});";
    let name = export_name("javascript", Language::Javascript, "assignment_expression", Some("function_expression"), source);
    assert_eq!(name, None);
}

// Pinned (tree-sitter.ts:7344-7351): outside the JS family nothing is a CommonJS export.
#[test]
fn python_assignment_is_no_commonjs_export() {
    let name = export_name("python", Language::Python, "assignment", None, "exports.run = f\n");
    assert_eq!(name, None);
}
