// codechi:test rit
//! Fork `name-matcher.ts:5260-5281`: `matchDartPrefixedCall`.

use super::match_dart_prefixed_call;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

/// What a row expects: the target id and how it was resolved, no edge, or left open.
#[derive(Debug, PartialEq)]
enum Expect {
    Answer(String, f64, ResolvedBy),
    NoEdge,
    Open,
}

#[test]
fn match_dart_prefixed_call_decides_calls_through_an_import_prefix() {
    let rows: [(&str, &str, &str, u32, Expect); 6] = [
        ("function", "import 'a.dart' as p;\nvoid main() { p.run(); }\n", "p.run", 2, Expect::Answer("run_a".into(), 0.9, ResolvedBy::Import)),
        ("constructor", "import 'a.dart' as p;\nvoid main() { p.Box(); }\n", "p.Box", 2, Expect::Answer("box".into(), 0.9, ResolvedBy::Import)),
        ("local hides", "import 'a.dart' as p;\nvoid main() { var p = 1; p.run(); }\n", "p.run", 2, Expect::Open),
        ("parameter hides", "import 'a.dart' as p;\nvoid main(int p) { p.run(); }\n", "p.run", 2, Expect::Open),
        ("named constructor", "import 'a.dart' as p;\nvoid main() { const p.Box.named(); }\n", "p.named", 2, Expect::NoEdge),
        ("not a prefix", "import 'a.dart' as p;\nvoid main() { q.run(); }\n", "q.run", 2, Expect::Open),
    ];
    for (label, main, name, line, expected) in rows {
        assert_eq!(decide(main, name, line), expected, "{label}");
    }
    let twice = "import 'a.dart' as p;\nimport 'b.dart' as p;\nvoid main() { p.run(); }\n";
    assert_eq!(decide(twice, "p.run", 3), Expect::NoEdge, "two namesakes");
}

/// The decision for the call `name` on `line` of `lib/main.dart` holding `main`, beside `lib/a.dart` (`run`, `Box`)
/// and `lib/b.dart` (`run`).
fn decide(main: &str, name: &str, line: u32) -> Expect {
    let mut ctx = context_of(vec![
        node("run_a", NodeKind::Function, "run", "run", "lib/a.dart", Language::Dart, 1),
        node("box", NodeKind::Class, "Box", "Box", "lib/a.dart", Language::Dart, 2),
        node("run_b", NodeKind::Function, "run", "run", "lib/b.dart", Language::Dart, 1),
    ]);
    ctx.add_file("pubspec.yaml", "name: app\n");
    ctx.add_file("lib/a.dart", "void run() {}\nclass Box { Box(); Box.named(); }\n");
    ctx.add_file("lib/b.dart", "void run() {}\n");
    ctx.add_file("lib/main.dart", main);
    let r = uref("main", name, EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, line);
    match match_dart_prefixed_call(&r, &ctx, &ExactNameMemo::default()) {
        Some(Some(found)) => Expect::Answer(found.target_node_id, found.confidence, found.resolved_by),
        Some(None) => Expect::NoEdge,
        None => Expect::Open,
    }
}
