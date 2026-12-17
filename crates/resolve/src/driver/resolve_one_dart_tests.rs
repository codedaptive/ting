// codechi:test rit
//! Dart self-reference and chain-link decisions through `resolve_one`.

use super::ReferenceResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn type_reference(language: Language, from: &str, line: u32) -> Option<String> {
    let file = "types.source";
    let mut ctx = context_of(vec![
        node("node", NodeKind::Class, "Node", "Node", file, language, 1),
        node("other", NodeKind::Class, "Other", "Other", file, language, 4),
    ]);
    ctx.add_file(file, "class Node {\n  Node next;\n}\nclass Other {\n  Node next;\n}\n");
    let mut r = uref(from, "Node", EdgeKind::References.into(), file, language, line);
    r.column = 6;
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|found| found.target_node_id)
}

fn call(language: Language, from: &str, name: &str, line: &str) -> Option<String> {
    let file = "caller.source";
    let mut ctx = context_of(vec![node(
        "method", NodeKind::Method, name, name, "methods.source", language, 1,
    )]);
    ctx.add_file(file, line);
    let mut r = uref(from, name, EdgeKind::Calls.into(), file, language, 1);
    let end = line.find(name).unwrap() + name.len();
    r.column = u32::try_from(line[..end].encode_utf16().count()).unwrap();
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|found| found.target_node_id)
}

fn local_scope_answer(language: Language, kind: ReferenceKind, name: &str, source: &str, line: u32) -> Option<String> {
    let file = "caller.source";
    let mut ctx = context_of(vec![node("method", NodeKind::Method, name, name, file, language, 1)]);
    ctx.add_file(file, source);
    let text = source.lines().nth((line - 1) as usize).unwrap();
    let start = text.rfind(name).unwrap();
    let column = if kind == ReferenceKind::FunctionRef { start } else { start + name.len() };
    let mut r = uref("caller", name, kind, file, language, line);
    r.column = u32::try_from(text[..column].encode_utf16().count()).unwrap();
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|found| found.target_node_id)
}

fn dart_node(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str, line: u32) -> ::shared::Node {
    node(id, kind, name, qualified, file, Language::Dart, line)
}

fn chain_result(ctx: &::resolve_base::context::MemoryContext, file: &str, source: &str, line: u32, name: &str) -> Option<String> {
    let text = source.lines().nth((line - 1) as usize).unwrap();
    let mut r = uref("caller", name, EdgeKind::Calls.into(), file, Language::Dart, line);
    r.column = u32::try_from(text[..text.rfind(name).unwrap() + name.len()].encode_utf16().count()).unwrap();
    ReferenceResolver::new(ctx).resolve_one(&r).map(|m| m.target_node_id)
}

mod integration {
    use super::*;

    // Fork src/resolution/index.ts:1633-1636, #2327.
    #[test]
    fn zit_dart_type_reference_to_self_is_dropped() {
        assert_eq!(type_reference(Language::Dart, "node", 2), None);
    }

    // Fork src/resolution/index.ts:1633-1636: only a target equal to the source is dropped.
    #[test]
    fn zit_dart_type_reference_from_another_class_is_kept() {
        assert_eq!(type_reference(Language::Dart, "other", 5).as_deref(), Some("node"));
    }

    // Fork src/resolution/index.ts:1633-1636: the self-reference rule is Dart-only.
    #[test]
    fn zit_java_type_reference_to_self_is_kept() {
        assert_eq!(type_reference(Language::Java, "node", 2).as_deref(), Some("node"));
    }

    // Fork src/resolution/index.ts:1633-1636: the self-reference rule applies only to references.
    #[test]
    fn zit_dart_call_to_self_is_kept() {
        assert_eq!(call(Language::Dart, "method", "retry", "    retry();").as_deref(), Some("method"));
    }

    // Fork src/resolution/index.ts:1719 and name-matcher.ts:5394-5396.
    #[test]
    fn zit_dart_bare_chain_link_is_dropped() {
        assert_eq!(call(Language::Dart, "caller", "withPassword", "    LoginState().withEmail(e).withPassword(p);"), None);
    }

    // Fork src/resolution/name-matcher.ts:5347-5358,5365-5368: a receiver-less call is not a chain link.
    #[test]
    fn zit_dart_receiver_less_call_is_kept() {
        assert_eq!(call(Language::Dart, "caller", "withPassword", "    withPassword(p);").as_deref(), Some("method"));
    }

    // Fork src/resolution/name-matcher.ts:5344-5357: a spread is not a receiver.
    #[test]
    fn zit_dart_spread_call_is_kept() {
        assert_eq!(call(Language::Dart, "caller", "items", "    ...items()").as_deref(), Some("method"));
    }

    // Fork src/resolution/name-matcher.ts:5365-5368: the chain-link gate is Dart-only.
    #[test]
    fn zit_typescript_bare_chain_link_is_kept() {
        assert_eq!(call(Language::Typescript, "caller", "withPassword", "    LoginState().withEmail(e).withPassword(p);").as_deref(), Some("method"));
    }

    // Fork dart-local-scope.ts:50-77: factory parameters shadow function values.
    #[test]
    fn zit_dart_local_factory_parameter_hides_current() {
        let source = "factory Context({Style? style, String? current}) {\n    return Context._(style, current);\n  }\n";
        assert_eq!(local_scope_answer(Language::Dart, ReferenceKind::FunctionRef, "current", source, 2), None);
    }

    // Fork dart-local-scope.ts:50-77: block variables shadow function values.
    #[test]
    fn zit_dart_local_block_variable_hides_relative() {
        let source = "  int f(String a) {\n    var relative = g(a);\n    if (!isRelative(relative)) return 1;\n    return 0;\n  }\n";
        assert_eq!(local_scope_answer(Language::Dart, ReferenceKind::FunctionRef, "relative", source, 3), None);
    }

    // Fork dart-local-scope.ts:65-77: no local binding leaves the answer alone.
    #[test]
    fn zit_dart_local_unbound_relative_is_kept() {
        let source = "  int f(String a) {\n    if (!isRelative(relative)) return 1;\n    return 0;\n  }\n";
        assert_eq!(local_scope_answer(Language::Dart, ReferenceKind::FunctionRef, "relative", source, 2).as_deref(), Some("method"));
    }

    // Fork dart-local-scope.ts:72-76: a local function is not dropped.
    #[test]
    fn zit_dart_local_function_call_is_kept() {
        let source = "void f() {\n  int create() => 2;\n  create();\n}\n";
        assert_eq!(local_scope_answer(Language::Dart, EdgeKind::Calls.into(), "create", source, 3).as_deref(), Some("method"));
    }

    // Fork dart-local-scope.ts:53-55: the gate is Dart-only.
    #[test]
    fn zit_dart_local_java_variable_does_not_hide() {
        let source = "void f() {\n  var relative = g();\n  consume(relative);\n}\n";
        assert_eq!(local_scope_answer(Language::Java, ReferenceKind::FunctionRef, "relative", source, 3).as_deref(), Some("method"));
    }

    // Fork name-matcher.ts:5382-5406; dart-lang/path lib/src/context.dart:184-185.
    #[test]
    fn zit_dart_chain_call_head_uses_its_return_type() {
        let source = "class Context {\n  ParsedPath _parse(String path) => ParsedPath();\n  String extension(String path, [int level = 1]) =>\n      _parse(path).extension(level);\n}\nclass ParsedPath {\n  String extension(int level) => '';\n}\n";
        let mut parse = dart_node("parse", NodeKind::Method, "_parse", "Context::_parse", "lib/context.dart", 2);
        parse.return_type = Some("ParsedPath".into());
        let mut ctx = context_of(vec![
            dart_node("context", NodeKind::Class, "Context", "Context", "lib/context.dart", 1), parse,
            dart_node("parsed", NodeKind::Class, "ParsedPath", "ParsedPath", "lib/context.dart", 6),
            dart_node("extension", NodeKind::Method, "extension", "ParsedPath::extension", "lib/context.dart", 7),
        ]);
        ctx.add_file("lib/context.dart", source);
        assert_eq!(chain_result(&ctx, "lib/context.dart", source, 4, "extension").as_deref(), Some("extension"));
    }

    // Fork name-matcher.ts:5382-5406; dart-lang/path lib/src/context.dart:637.
    #[test]
    fn zit_dart_chain_this_selects_enclosing_method() {
        let source = "class Context {\n  String relative(String child, {String? from}) => '';\n  void compare(String child, String parent) {\n      relative = this.relative(child, from: parent);\n  }\n}\n";
        let mut ctx = context_of(vec![
            dart_node("context", NodeKind::Class, "Context", "Context", "lib/context.dart", 1),
            dart_node("relative", NodeKind::Method, "relative", "Context::relative", "lib/context.dart", 2),
        ]);
        ctx.add_file("lib/context.dart", source);
        assert_eq!(chain_result(&ctx, "lib/context.dart", source, 4, "relative").as_deref(), Some("relative"));
    }

    // Fork name-matcher.ts:5382-5406; dart-lang/path lib/src/path_map.dart:27-35.
    #[test]
    fn zit_dart_chain_nullable_prefixed_parameter_selects_equals() {
        let source = "static Map<String?, V> _create<V>(p.Context? context) {\n  return LinkedHashMap(\n      equals: (path1, path2) {\n        return context!.equals(path1, path2);\n      });\n}\n";
        let mut ctx = context_of(vec![
            dart_node("context", NodeKind::Class, "Context", "Context", "lib/context.dart", 1),
            dart_node("equals", NodeKind::Method, "equals", "Context::equals", "lib/context.dart", 2),
        ]);
        ctx.add_file("lib/path_map.dart", source);
        ctx.add_file("lib/context.dart", "class Context {\n bool equals(String a, String b) => true;\n}\n");
        assert_eq!(chain_result(&ctx, "lib/path_map.dart", source, 4, "equals").as_deref(), Some("equals"));
    }

    // Fork name-matcher.ts:5382-5406; dart-lang/path test/io_test.dart:71 and lib/path.dart.
    #[test]
    fn zit_dart_chain_prefixed_constant_initializer_selects_join() {
        let source = "import '../lib/path.dart' as path;\nvoid test() {\n  expect(path.absolute('foo/bar'), equals(path.context.join(dir, 'foo/bar')));\n}\n";
        let mut create = dart_node("create", NodeKind::Function, "createInternal", "createInternal", "lib/path.dart", 2);
        create.return_type = Some("Context".into());
        let mut ctx = context_of(vec![
            dart_node("context-value", NodeKind::Constant, "context", "context", "lib/path.dart", 1), create,
            dart_node("context", NodeKind::Class, "Context", "Context", "lib/context.dart", 1),
            dart_node("join", NodeKind::Method, "join", "Context::join", "lib/context.dart", 2),
        ]);
        ctx.add_file("pubspec.yaml", "name: path\n");
        ctx.add_file("test/io_test.dart", source);
        ctx.add_file("lib/path.dart", "final context = createInternal();\nContext createInternal() => Context();\n");
        ctx.add_file("lib/context.dart", "class Context {\n String join(String a, String b) => '';\n}\n");
        assert_eq!(chain_result(&ctx, "test/io_test.dart", source, 3, "join").as_deref(), Some("join"));
    }

    // Fork name-matcher.ts:5382-5406; dart-lang/path test/path_test.dart:23 and lib/src/style.dart:11-14,83-84.
    #[test]
    fn zit_dart_chain_prefixed_static_constant_selects_to_string() {
        let source = "import '../lib/path.dart' as path;\nvoid test() {\n  expect(path.Style.posix.toString(), 'posix');\n}\n";
        let mut posix = dart_node("posix", NodeKind::Constant, "posix", "Style::posix", "lib/path.dart", 2);
        posix.is_static = Some(true);
        let mut ctx = context_of(vec![
            dart_node("style", NodeKind::Class, "Style", "Style", "lib/path.dart", 1), posix,
            dart_node("string", NodeKind::Method, "toString", "Style::toString", "lib/path.dart", 3),
        ]);
        ctx.add_file("pubspec.yaml", "name: path\n");
        ctx.add_file("test/path_test.dart", source);
        ctx.add_file("lib/path.dart", "abstract class Style {\n  static final Style posix = PosixStyle();\n  String toString() => name;\n}\n");
        assert_eq!(chain_result(&ctx, "test/path_test.dart", source, 3, "toString").as_deref(), Some("string"));
    }
}
