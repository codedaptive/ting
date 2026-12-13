//! Contract cases for the Dart local-scope gate.

use ::resolve_base_model::context::MemoryContext;
use ::resolve_base_model::test_support::uref;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef};
use ::shared_model::{EdgeKind, Language, ReferenceKind};
use resolve_dart_locals::gate_dart_local;
use resolve_name_memo::ExactNameMemo;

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
    let found = ResolvedRef::new(&r, "method", 0.9, ResolvedBy::ExactMatch);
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
    check(
        "void f() {\n  { var value = make(); }\n  |value();\n}",
        "value",
        EdgeKind::Calls.into(),
        Language::Dart,
        true,
    );
}

// Fork dart-local-scope.ts:163-166: a for-head variable binds in its loop.
#[test]
fn zit_for_variable_hides_in_loop() {
    check(
        "void f() {\n  for (var value in items) {\n    |value();\n  }\n}",
        "value",
        EdgeKind::Calls.into(),
        Language::Dart,
        false,
    );
}

// Fork dart-local-scope.ts:151-176: catch's parameter binds in its body.
#[test]
fn zit_catch_parameter_hides_in_handler() {
    check(
        "void f() {\n  try {} catch (e) {\n    consume(|e);\n  }\n}",
        "e",
        ReferenceKind::FunctionRef,
        Language::Dart,
        false,
    );
}

// Fork dart-local-scope.ts:347-350: case patterns bind their variables.
#[test]
fn zit_case_pattern_variable_hides() {
    check(
        "void f(Object obj) {\n  switch (obj) {\n    case Foo(:final value):\n      consume(|value);\n  }\n}",
        "value",
        ReferenceKind::FunctionRef,
        Language::Dart,
        false,
    );
}

// Fork dart-local-scope.ts:325-342,380-386: a class field is not a local.
#[test]
fn zit_class_field_does_not_hide() {
    check(
        "class C {\n  final value = make();\n  void f() { |value(); }\n}",
        "value",
        EdgeKind::Calls.into(),
        Language::Dart,
        true,
    );
}

// Fork dart-local-scope.ts:325-342: a top-level variable is not a local.
#[test]
fn zit_top_level_variable_does_not_hide() {
    check("final value = make();\nvoid f() { |value(); }", "value", EdgeKind::Calls.into(), Language::Dart, true);
}

mod members;
