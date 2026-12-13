use super::*;

fn member_read(name: &str, source: &str, want: Option<&str>) {
    let caller = "test/relative_test.dart";
    let file = "lib/src/context.dart";
    let mut getter = method("current", "Context", "current", file, 2);
    getter.start_column = 2;
    let mut other_getter = method("style", "Other", "style", "lib/src/other.dart", 2);
    other_getter.start_column = 2;
    let mut ctx = context_of(vec![
        dart_node("caller", NodeKind::Function, "relativeTest", "relativeTest", caller, 1),
        dart_node("context", NodeKind::Class, "Context", "Context", file, 1),
        getter,
        dart_node("other", NodeKind::Class, "Other", "Other", "lib/src/other.dart", 1),
        other_getter,
    ]);
    ctx.add_file(caller, source);
    ctx.add_file(file, "class Context {\n  String get current => _current ?? p.current;\n  final Style style;\n}\n");
    ctx.add_file("lib/src/other.dart", "class Other {\n  String get style => '';\n}\n");
    assert_eq!(
        answer(&ctx, caller, source, 2, name, EdgeKind::References),
        want.and_then(|id| expected(id, 0.9, Some(EdgeKind::Calls)))
    );
}

// Fork name-matcher.ts:6374-6392 and index.ts:1715.
#[test]
fn zit_member_read_getter() {
    member_read(
        "context.current",
        "void relativeTest(p.Context context, String prefix) {\n  if (context.current == '.') {}\n}\n",
        Some("current"),
    );
}

// Fork name-matcher.ts:6374-6392 and index.ts:1715, #2338.
#[test]
fn zit_member_read_field_not_other_getter() {
    member_read(
        "context.style",
        "void relativeTest(p.Context context, String prefix) {\n  if (context.style == '.') {}\n}\n",
        None,
    );
}

// Fork name-matcher.ts:6374-6392 and index.ts:1715.
#[test]
fn zit_member_read_untyped_receiver() {
    member_read("x.current", "void relativeTest() {\n  if (x.current == '.') {}\n}\n", None);
}
