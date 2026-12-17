// codechi:test rit
//! Dart receiver decisions through the resolution driver.

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn dart_node(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str, line: u32) -> Node {
    node(id, kind, name, qualified, file, Language::Dart, line)
}

fn answer(ctx: &MemoryContext, file: &str, source: &str, line: u32, name: &str, kind: EdgeKind)
    -> Option<(String, ResolvedBy, f64, Option<EdgeKind>)>
{
    let text = source.lines().nth((line - 1) as usize).unwrap();
    let end = text.rfind(name).unwrap() + name.len();
    let mut r = uref("caller", name, kind.into(), file, Language::Dart, line);
    r.column = u32::try_from(text[..end].encode_utf16().count()).unwrap();
    ReferenceResolver::new(ctx).resolve_one(&r)
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence, m.edge_kind))
}

fn expected(id: &str, confidence: f64, edge: Option<EdgeKind>) -> Option<(String, ResolvedBy, f64, Option<EdgeKind>)> {
    Some((id.into(), ResolvedBy::InstanceMethod, confidence, edge))
}

fn method(id: &str, owner: &str, name: &str, file: &str, line: u32) -> Node {
    dart_node(id, NodeKind::Method, name, &format!("{owner}::{name}"), file, line)
}

fn call_fixture(caller: &str, source: &str, line: u32, name: &str, owners: &[(&str, &str)], want: Option<(&str, f64)>) {
    let bare = name.rsplit_once('.').unwrap().1;
    let mut nodes = vec![dart_node("caller", NodeKind::Method, "dirname", "Context::dirname", caller, 1)];
    for &(id, owner) in owners {
        let file = if owner == "Context" { "lib/src/context.dart" } else { "lib/src/other.dart" };
        nodes.push(dart_node(&format!("class-{id}"), NodeKind::Class, owner, owner, file, 1));
        nodes.push(method(id, owner, bare, file, 2));
    }
    let mut ctx = context_of(nodes);
    ctx.add_file(caller, source);
    assert_eq!(answer(&ctx, caller, source, line, name, EdgeKind::Calls), want.and_then(|(id, c)| expected(id, c, None)));
}

fn member_read(name: &str, source: &str, want: Option<&str>) {
    let caller = "test/relative_test.dart";
    let file = "lib/src/context.dart";
    let mut getter = method("current", "Context", "current", file, 2);
    getter.start_column = 2;
    let mut other_getter = method("style", "Other", "style", "lib/src/other.dart", 2);
    other_getter.start_column = 2;
    let mut ctx = context_of(vec![
        dart_node("caller", NodeKind::Function, "relativeTest", "relativeTest", caller, 1),
        dart_node("context", NodeKind::Class, "Context", "Context", file, 1), getter,
        dart_node("other", NodeKind::Class, "Other", "Other", "lib/src/other.dart", 1), other_getter,
    ]);
    ctx.add_file(caller, source);
    ctx.add_file(file, "class Context {\n  String get current => _current ?? p.current;\n  final Style style;\n}\n");
    ctx.add_file("lib/src/other.dart", "class Other {\n  String get style => '';\n}\n");
    assert_eq!(answer(&ctx, caller, source, 2, name, EdgeKind::References), want.and_then(|id| expected(id, 0.9, Some(EdgeKind::Calls))));
}

fn extension_call(owner: &str, declaration: &str, receiver: &str, want: bool) {
    let file = "ext.dart";
    let source = format!("{declaration}\n  bool endsWith(String x) => true;\n}}\nvoid call() {{\n  {receiver}.endsWith('x');\n}}\n");
    let mut ctx = context_of(vec![
        dart_node("extension", NodeKind::Class, owner, owner, file, 1),
        method("target", owner, "endsWith", file, 2),
        dart_node("caller", NodeKind::Function, "call", "call", file, 4),
    ]);
    ctx.add_file(file, &source);
    assert_eq!(answer(&ctx, file, &source, 5, &format!("{receiver}.endsWith"), EdgeKind::Calls), if want { expected("target", 0.7, None) } else { None });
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
    assert_eq!(answer(&ctx, caller, source, line, "tester.pumpApp", EdgeKind::Calls), if same_file { expected("target", 0.7, None) } else { None });
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:25239-25290,32931-32932.
    #[test]
    fn zit_capitalized_receiver() {
        call_fixture("benchmark/benchmark.dart", "void bench() {\n  final context = p.Context(style: s);\n  context.relative('a');\n}\n", 3, "context.relative", &[("relative", "Context")], Some(("relative", 0.8)));
    }

    // Fork name-matcher.ts:25429-25440,32931-32932.
    #[test]
    fn zit_lone_receiver_guess() {
        call_fixture("lib/src/context.dart", "void dirname(String path) {\n  final parsed = _parse(path);\n  parsed.removeTrailingSeparators();\n}\n", 3, "parsed.removeTrailingSeparators", &[("remove", "ParsedPath")], Some(("remove", 0.7)));
    }

    // Fork name-matcher.ts:25447-25540,32931-32932.
    #[test]
    fn zit_receiver_word_guess() {
        call_fixture("lib/src/context.dart", "void dirname(String path) {\n  final parsed = _parse(path);\n  parsed.toString();\n}\n", 3, "parsed.toString", &[("parsed", "ParsedPath"), ("style", "Style")], Some(("parsed", 0.65)));
    }

    // Fork name-matcher.ts:22877-22884.
    #[test]
    fn zit_typed_parameter_receiver() {
        call_fixture("lib/src/parsed_path.dart", "factory ParsedPath.parse(String path, InternalStyle style) {\n  final root = style.getRoot(path);\n}\n", 2, "style.getRoot", &[("root", "InternalStyle"), ("other", "Other")], Some(("root", 0.9)));
    }

    // Fork name-matcher.ts:22877-22884.
    #[test]
    fn zit_constructor_local_receiver() {
        call_fixture("lib/src/context.dart", "void run() {\n  var lg = Logger(name);\n  lg.info('x');\n}\n", 3, "lg.info", &[("info", "Logger"), ("other", "Sink")], Some(("info", 0.9)));
    }

    // Fork name-matcher.ts:6374-6392 and index.ts:1715.
    #[test]
    fn zit_member_read_getter() {
        member_read("context.current", "void relativeTest(p.Context context, String prefix) {\n  if (context.current == '.') {}\n}\n", Some("current"));
    }

    // Fork name-matcher.ts:6374-6392 and index.ts:1715, #2338.
    #[test]
    fn zit_member_read_field_not_other_getter() {
        member_read("context.style", "void relativeTest(p.Context context, String prefix) {\n  if (context.style == '.') {}\n}\n", None);
    }

    // Fork name-matcher.ts:6374-6392 and index.ts:1715.
    #[test]
    fn zit_member_read_untyped_receiver() {
        member_read("x.current", "void relativeTest() {\n  if (x.current == '.') {}\n}\n", None);
    }

    // Fork name-matcher.ts:6860-6868,25429-25431.
    #[test]
    fn zit_std_method_unrelated_receiver() {
        call_fixture("lib/src/context.dart", "void run() {\n  name.endsWith('x');\n}\n", 2, "name.endsWith", &[("ends", "Matcher")], None);
    }

    // Fork name-matcher.ts:6860-6868,25429-25431: `fooMatcher` names no class (strategy 2 passes) but shares the
    // owner's word, so the lone guess keeps the std name.
    #[test]
    fn zit_std_method_named_receiver() {
        call_fixture("lib/src/context.dart", "void run() {\n  fooMatcher.endsWith('x');\n}\n", 2, "fooMatcher.endsWith", &[("ends", "Matcher")], Some(("ends", 0.7)));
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
    fn zit_unnamed_extension_other_library() { unnamed_extension(false); }

    // Fork name-matcher.ts:25361-25366.
    #[test]
    fn zit_unnamed_extension_same_file() { unnamed_extension(true); }
}
