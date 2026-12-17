// codechi:test rit
//! Fork `name-matcher.ts:5224-5227`: `isDartPrivateOfAnotherLibrary`.

use super::is_dart_private_of_another_library::is_dart_private_of_another_library;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind, Visibility};

fn private_elsewhere(file: &str, visibility: Option<Visibility>, language: Language) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/main.dart", "part 'part.dart';\n");
    ctx.add_file("lib/part.dart", "part of 'main.dart';\n");
    let mut n: Node = node("n", NodeKind::Function, "_helper", "_helper", file, language, 1);
    n.visibility = visibility;
    let r = uref("caller", "_helper", EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, 1);
    is_dart_private_of_another_library(&n, &r, &ctx, &ExactNameMemo::default())
}

#[test]
fn dart_a_private_of_another_library_is_one() {
    assert!(private_elsewhere("lib/other.dart", Some(Visibility::Private), Language::Dart));
}

#[test]
fn dart_a_private_in_a_part_of_the_library_is_none() {
    assert!(!private_elsewhere("lib/part.dart", Some(Visibility::Private), Language::Dart));
}

#[test]
fn dart_a_public_or_another_languages_declaration_is_none() {
    assert!(!private_elsewhere("lib/other.dart", None, Language::Dart));
    assert!(!private_elsewhere("lib/other.dart", Some(Visibility::Private), Language::Kotlin));
}
