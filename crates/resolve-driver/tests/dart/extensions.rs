use super::*;

fn extension_call(owner: &str, declaration: &str, receiver: &str, want: bool) {
    let file = "ext.dart";
    let source = format!(
        "{declaration}\n  bool endsWith(String x) => true;\n}}\nvoid call() {{\n  {receiver}.endsWith('x');\n}}\n"
    );
    let mut ctx = context_of(vec![
        dart_node("extension", NodeKind::Class, owner, owner, file, 1),
        method("target", owner, "endsWith", file, 2),
        dart_node("caller", NodeKind::Function, "call", "call", file, 4),
    ]);
    ctx.add_file(file, &source);
    assert_eq!(
        answer(&ctx, file, &source, 5, &format!("{receiver}.endsWith"), EdgeKind::Calls),
        if want { expected("target", 0.7, None) } else { None }
    );
}

fn unnamed_extension(same_file: bool) {
    let file = "packages/a/test/helpers/pump_app.dart";
    let other = "packages/b/test/app_test.dart";
    let extension = "extension on WidgetTester {\n  void pumpApp() {}\n}\nvoid call() {\n  tester.pumpApp();\n}\n";
    let external = "void call() {\n  tester.pumpApp();\n}\n";
    let caller = if same_file { file } else { other };
    let source = if same_file { extension } else { external };
    let line = if same_file { 5 } else { 2 };
    let mut ctx = context_of(vec![
        dart_node("extension", NodeKind::Class, "anonymous", "anonymous", file, 1),
        method("target", "anonymous", "pumpApp", file, 2),
        dart_node("caller", NodeKind::Function, "call", "call", caller, if same_file { 4 } else { 1 }),
    ]);
    ctx.add_file("packages/a/pubspec.yaml", "name: a\n");
    ctx.add_file("packages/b/pubspec.yaml", "name: b\n");
    ctx.add_file(file, extension);
    ctx.add_file(other, external);
    assert_eq!(
        answer(&ctx, caller, source, line, "tester.pumpApp", EdgeKind::Calls),
        if same_file { expected("target", 0.7, None) } else { None }
    );
}

// Fork name-matcher.ts:6886-6893.
#[test]
fn zit_extension_receiver_does_not_name_on_type() {
    extension_call("RxStringExt", "extension RxStringExt on Rx<String> {", "ext", false);
}

// Fork name-matcher.ts:6886-6893.
#[test]
fn zit_extension_receiver_names_on_type() {
    extension_call("StringX", "extension StringX on String {", "string", true);
}

// Fork name-matcher.ts:25361-25366.
#[test]
fn zit_unnamed_extension_other_library() {
    unnamed_extension(false);
}

// Fork name-matcher.ts:25361-25366.
#[test]
fn zit_unnamed_extension_same_file() {
    unnamed_extension(true);
}
