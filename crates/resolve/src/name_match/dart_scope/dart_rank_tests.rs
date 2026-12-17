// codechi:test rit
//! Fork `name-matcher.ts:14688-14689`: the Dart ranking branches.

use super::dart_rank::dart_rank;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const MAIN: &str = "import 'other.dart' as o;\nimport 'other.dart';\npart 'own.dart';\n\
                    void run() { family(); x.family(); }\nReport a;\no.Report b;\n";

fn ranked(name: &str, kind: EdgeKind, language: Language, line: u32, column: u32) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pubspec.yaml", "name: app\n");
    ctx.add_file("lib/main.dart", MAIN);
    ctx.add_file("lib/own.dart", "part of 'main.dart';\n");
    ctx.add_file("lib/other.dart", "");
    let kind_of = if name == "Report" { NodeKind::Class } else { NodeKind::Function };
    let nodes: Vec<Node> = ["lib/other.dart", "lib/own.dart"]
        .iter()
        .enumerate()
        .map(|(i, file)| node(&format!("n{i}"), kind_of, name, name, file, Language::Dart, 1))
        .collect();
    let mut r = uref("caller", name, kind.into(), "lib/main.dart", language, line);
    r.column = column;
    dart_rank(nodes, &r, &ctx, &ExactNameMemo::default()).into_iter().map(|n| n.id).collect()
}

#[test]
fn dart_a_bare_call_and_an_unprefixed_type_keep_their_own_library() {
    assert_eq!(ranked("family", EdgeKind::Calls, Language::Dart, 4, 13), vec!["n1".to_owned()]);
    assert_eq!(ranked("Report", EdgeKind::References, Language::Dart, 5, 0), vec!["n1".to_owned()]);
}

#[test]
fn dart_a_call_with_a_receiver_and_a_prefixed_type_are_not_ranked() {
    assert_eq!(ranked("family", EdgeKind::Calls, Language::Dart, 4, 25), vec!["n0".to_owned(), "n1".to_owned()]);
    assert_eq!(ranked("Report", EdgeKind::References, Language::Dart, 6, 2), vec!["n0".to_owned(), "n1".to_owned()]);
}

#[test]
fn dart_another_language_is_not_ranked() {
    assert_eq!(ranked("family", EdgeKind::Calls, Language::Kotlin, 4, 13), vec!["n0".to_owned(), "n1".to_owned()]);
}
