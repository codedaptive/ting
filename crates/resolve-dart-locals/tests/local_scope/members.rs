use super::*;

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
    check(
        "void f(int value) {\n  x. // receiver\n    |value();\n}",
        "value",
        EdgeKind::Calls.into(),
        Language::Dart,
        true,
    );
}

// Fork dart-local-scope.ts:123-127: literal contents are blanked before binding.
#[test]
fn zit_string_declaration_binds_nothing() {
    check(
        "void f() {\n  print('final value = 1;');\n  |value();\n}",
        "value",
        EdgeKind::Calls.into(),
        Language::Dart,
        true,
    );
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
    check(
        "void f(int value) {\n  {\n    int value() => 2;\n    |value();\n  }\n}",
        "value",
        EdgeKind::Calls.into(),
        Language::Dart,
        true,
    );
}

// Fork dart-local-scope.ts:57-58: qualified names are not plain names.
#[test]
fn zit_qualified_name_keeps_answer() {
    check("void f(int value) {\n  |x.value();\n}", "x.value", EdgeKind::Calls.into(), Language::Dart, true);
}

// Fork dart-local-scope.ts:90-105: call columns are UTF-16 and sit just past the name.
#[test]
fn zit_utf16_call_column_selects_the_bare_occurrence() {
    check(
        "void f(int value) {\n  consume('😀', x.value(), |value());\n}",
        "value",
        EdgeKind::Calls.into(),
        Language::Dart,
        false,
    );
}

// Fork dart-local-scope.ts:90-105: function-value columns are UTF-16 at the name.
#[test]
fn zit_utf16_function_ref_column_selects_the_bare_occurrence() {
    check(
        "void f(int value) {\n  consume('😀', x.value, |value);\n}",
        "value",
        ReferenceKind::FunctionRef,
        Language::Dart,
        false,
    );
}
