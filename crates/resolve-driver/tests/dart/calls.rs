use super::*;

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
    assert_eq!(
        answer(&ctx, caller, source, line, name, EdgeKind::Calls),
        want.and_then(|(id, c)| expected(id, c, None))
    );
}

// Fork name-matcher.ts:25239-25290,32931-32932.
#[test]
fn zit_capitalized_receiver() {
    call_fixture(
        "benchmark/benchmark.dart",
        "void bench() {\n  final context = p.Context(style: s);\n  context.relative('a');\n}\n",
        3,
        "context.relative",
        &[("relative", "Context")],
        Some(("relative", 0.8)),
    );
}

// Fork name-matcher.ts:25429-25440,32931-32932.
#[test]
fn zit_lone_receiver_guess() {
    call_fixture(
        "lib/src/context.dart",
        "void dirname(String path) {\n  final parsed = _parse(path);\n  parsed.removeTrailingSeparators();\n}\n",
        3,
        "parsed.removeTrailingSeparators",
        &[("remove", "ParsedPath")],
        Some(("remove", 0.7)),
    );
}

// Fork name-matcher.ts:25447-25540,32931-32932.
#[test]
fn zit_receiver_word_guess() {
    call_fixture(
        "lib/src/context.dart",
        "void dirname(String path) {\n  final parsed = _parse(path);\n  parsed.toString();\n}\n",
        3,
        "parsed.toString",
        &[("parsed", "ParsedPath"), ("style", "Style")],
        Some(("parsed", 0.65)),
    );
}

// Fork name-matcher.ts:22877-22884.
#[test]
fn zit_typed_parameter_receiver() {
    call_fixture(
        "lib/src/parsed_path.dart",
        "factory ParsedPath.parse(String path, InternalStyle style) {\n  final root = style.getRoot(path);\n}\n",
        2,
        "style.getRoot",
        &[("root", "InternalStyle"), ("other", "Other")],
        Some(("root", 0.9)),
    );
}

// Fork name-matcher.ts:22877-22884.
#[test]
fn zit_constructor_local_receiver() {
    call_fixture(
        "lib/src/context.dart",
        "void run() {\n  var lg = Logger(name);\n  lg.info('x');\n}\n",
        3,
        "lg.info",
        &[("info", "Logger"), ("other", "Sink")],
        Some(("info", 0.9)),
    );
}

// Fork name-matcher.ts:6860-6868,25429-25431.
#[test]
fn zit_std_method_unrelated_receiver() {
    call_fixture(
        "lib/src/context.dart",
        "void run() {\n  name.endsWith('x');\n}\n",
        2,
        "name.endsWith",
        &[("ends", "Matcher")],
        None,
    );
}

// Fork name-matcher.ts:6860-6868,25429-25431: `fooMatcher` names no class (strategy 2 passes) but shares the
// owner's word, so the lone guess keeps the std name.
#[test]
fn zit_std_method_named_receiver() {
    call_fixture(
        "lib/src/context.dart",
        "void run() {\n  fooMatcher.endsWith('x');\n}\n",
        2,
        "fooMatcher.endsWith",
        &[("ends", "Matcher")],
        Some(("ends", 0.7)),
    );
}
