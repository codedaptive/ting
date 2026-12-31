// codechi:test rit
//! Fork `name-matcher.ts:5253-5258`: `preferOwnDartLibrary`.

use super::prefer_own_dart_library::prefer_own_dart_library;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn kept(candidates: Vec<Node>) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pubspec.yaml", "name: app\n");
    ctx.add_file("lib/main.dart", "import 'other.dart';\npart 'own.dart';\nvoid run() { family(); }\n");
    ctx.add_file("lib/own.dart", "part of 'main.dart';\nvoid family() {}\n");
    ctx.add_file("lib/other.dart", "void family() {}\n");
    let r = uref("caller", "family", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 3);
    prefer_own_dart_library(candidates, &r, &ctx, &ExactNameMemo::default()).into_iter().map(|n| n.id).collect()
}

fn function(id: &str, qualified: &str, file: &str) -> Node {
    node(id, NodeKind::Function, "family", qualified, file, Language::Dart, 2)
}

#[test]
fn dart_the_own_librarys_declaration_shadows_imported_ones_and_members_stay() {
    let candidates = vec![
        function("imported", "family", "lib/other.dart"),
        function("own", "family", "lib/own.dart"),
        function("member", "Box::family", "lib/other.dart"),
    ];
    assert_eq!(kept(candidates), vec!["own".to_owned(), "member".to_owned()]);
}

#[test]
fn dart_no_own_declaration_keeps_every_candidate() {
    let candidates = vec![function("a", "family", "lib/other.dart"), function("b", "family", "lib/else.dart")];
    assert_eq!(kept(candidates), vec!["a".to_owned(), "b".to_owned()]);
}

#[test]
fn dart_a_single_library_declaration_is_left_alone() {
    assert_eq!(kept(vec![function("imported", "family", "lib/other.dart")]), vec!["imported".to_owned()]);
}
