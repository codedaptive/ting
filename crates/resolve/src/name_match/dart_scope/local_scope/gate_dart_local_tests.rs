// codechi:test rit
//! Contract cases for the Dart local-scope gate.

use super::gate_dart_local::gate_dart_local;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, ReferenceKind};

// `|` marks the beginning of the reference, not part of the source.
fn check(source: &str, name: &str, kind: ReferenceKind, language: Language, keep: bool) {
    let marker = source.find('|').unwrap();
    let before = &source[..marker];
    let line = u32::try_from(before.bytes().filter(|b| *b == b'\n').count() + 1).unwrap();
    let line_before = before.rsplit('\n').next().unwrap();
    let end = if kind == ReferenceKind::FunctionRef { 0 } else { name.len() };
    let column = line_before.encode_utf16().count() + name[..end].encode_utf16().count();
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.dart", &source.replacen('|', "", 1));
    let mut r = uref("caller", name, kind, "main.dart", language, line);
    r.column = u32::try_from(column).unwrap();
    let found = ResolvedRef {
        original: r.clone(),
        target_node_id: "method".into(),
        confidence: 0.9,
        resolved_by: ResolvedBy::ExactMatch,
        edge_kind: None,
        metadata: None,
        by_name: false,
        also_targets: vec![],
    };
    let result = gate_dart_local(Some(found.clone()), &r, &ctx, &ExactNameMemo::default());
    assert_eq!(result, if keep { Some(found) } else { None });
}

// Fork dart-local-scope.ts:151-176: a parameter binds in the function body.
#[test]
fn zit_parameter_hides_function_ref() {
    check("void f(String value) {\n  consume(|value);\n}", "value", ReferenceKind::FunctionRef, Language::Dart, false);
}

// Fork dart-local-scope.ts:54-56,151-176: the same parameter also hides calls.
#[test]
fn zit_parameter_hides_call() {
    check("void f(void Function() value) {\n  |value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, false);
}

// Fork dart-local-scope.ts:325-346: a block local starts at its declaration.
#[test]
fn zit_block_local_does_not_hide_before_declaration() {
    check("void f() {\n  |value();\n  var value = make();\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:325-346: a local hides through its enclosing block.
#[test]
fn zit_block_local_hides_after_declaration() {
    check("void f() {\n  var value = make();\n  |value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, false);
}

// Fork dart-local-scope.ts:335-346: a local does not outlive its block.
#[test]
fn zit_block_local_does_not_hide_after_block() {
    check("void f() {\n  { var value = make(); }\n  |value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:163-166: a for-head variable binds in its loop.
#[test]
fn zit_for_variable_hides_in_loop() {
    check("void f() {\n  for (var value in items) {\n    |value();\n  }\n}", "value", EdgeKind::Calls.into(), Language::Dart, false);
}

// Fork dart-local-scope.ts:151-176: catch's parameter binds in its body.
#[test]
fn zit_catch_parameter_hides_in_handler() {
    check("void f() {\n  try {} catch (e) {\n    consume(|e);\n  }\n}", "e", ReferenceKind::FunctionRef, Language::Dart, false);
}

// Fork dart-local-scope.ts:347-350: case patterns bind their variables.
#[test]
fn zit_case_pattern_variable_hides() {
    check("void f(Object obj) {\n  switch (obj) {\n    case Foo(:final value):\n      consume(|value);\n  }\n}", "value", ReferenceKind::FunctionRef, Language::Dart, false);
}

// Fork dart-local-scope.ts:325-342,380-386: a class field is not a local.
#[test]
fn zit_class_field_does_not_hide() {
    check("class C {\n  final value = make();\n  void f() { |value(); }\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:325-342: a top-level variable is not a local.
#[test]
fn zit_top_level_variable_does_not_hide() {
    check("final value = make();\nvoid f() { |value(); }", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:65-70: a receiver's dot keeps the member.
#[test]
fn zit_object_member_keeps_answer() {
    check("void f(int value) {\n  x.|value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:65-70: this.member is not the local.
#[test]
fn zit_this_member_keeps_answer() {
    check("void f(int value) {\n  this.|value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:65-70: a cascade member is not the local.
#[test]
fn zit_cascade_member_keeps_answer() {
    check("void f(int value) {\n  x..|value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:65-70: the receiver dot can end the previous line.
#[test]
fn zit_previous_line_dot_keeps_answer() {
    check("void f(int value) {\n  x. // receiver\n    |value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:123-127: literal contents are blanked before binding.
#[test]
fn zit_string_declaration_binds_nothing() {
    check("void f() {\n  print('final value = 1;');\n  |value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:123-127: comment contents are blanked before binding.
#[test]
fn zit_comment_declaration_binds_nothing() {
    check("void f() {\n  // final value = 1;\n  |value();\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:54-56: references other than function_ref are untouched.
#[test]
fn zit_references_kind_keeps_answer() {
    check("void f(int value) {\n  consume(|value);\n}", "value", EdgeKind::References.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:54-55: other languages are untouched.
#[test]
fn zit_non_dart_keeps_answer() {
    check("void f(int value) {\n  |value();\n}", "value", EdgeKind::Calls.into(), Language::Java, true);
}

// Fork dart-local-scope.ts:54-55: a missing answer remains missing.
#[test]
fn zit_none_stays_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.dart", "void f(int value) { value(); }");
    let mut r = uref("caller", "value", EdgeKind::Calls.into(), "main.dart", Language::Dart, 1);
    r.column = 27;
    assert_eq!(gate_dart_local(None, &r, &ctx, &ExactNameMemo::default()), None);
}

// Fork dart-local-scope.ts:72-77,177-179: the nearest local function keeps its answer.
#[test]
fn zit_nearest_local_function_keeps_answer() {
    check("void f(int value) {\n  {\n    int value() => 2;\n    |value();\n  }\n}", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:57-58: qualified names are not plain names.
#[test]
fn zit_qualified_name_keeps_answer() {
    check("void f(int value) {\n  |x.value();\n}", "x.value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:90-105: call columns are UTF-16 and sit just past the name.
#[test]
fn zit_utf16_call_column_selects_the_bare_occurrence() {
    check("void f(int value) {\n  consume('😀', x.value(), |value());\n}", "value", EdgeKind::Calls.into(), Language::Dart, false);
}

// Fork dart-local-scope.ts:90-105: function-value columns are UTF-16 at the name.
#[test]
fn zit_utf16_function_ref_column_selects_the_bare_occurrence() {
    check("void f(int value) {\n  consume('😀', x.value, |value);\n}", "value", ReferenceKind::FunctionRef, Language::Dart, false);
}
