// codechi:test rit
//! Fork `name-matcher.ts:5207-5212`: `isDartTopLevelVisible`.

use super::is_dart_top_level_visible::is_dart_top_level_visible;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn visible(candidate: &Node, prefix: Option<&str>) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pubspec.yaml", "name: app\n");
    ctx.add_file("lib/main.dart", "import 'tool.dart' as t;\nvoid run() {}\n");
    ctx.add_file("lib/tool.dart", "class Report {}\n");
    ctx.add_file("lib/other.dart", "class Report {}\n");
    let r = uref("caller", "Report", EdgeKind::References.into(), "lib/main.dart", Language::Dart, 2);
    is_dart_top_level_visible(candidate, &r, prefix, &ctx, &ExactNameMemo::default())
}

fn class_in(file: &str) -> Node {
    node("c", NodeKind::Class, "Report", "Report", file, Language::Dart, 1)
}

#[test]
fn dart_without_a_prefix_only_unprefixed_imports_count() {
    assert!(!visible(&class_in("lib/tool.dart"), None));
    assert!(!visible(&class_in("lib/other.dart"), None));
}

#[test]
fn dart_through_a_prefix_its_imports_count() {
    assert!(visible(&class_in("lib/tool.dart"), Some("t")));
    assert!(!visible(&class_in("lib/other.dart"), Some("t")));
}

#[test]
fn dart_a_member_is_always_visible() {
    let member = node("m", NodeKind::Method, "Report", "Other::Report", "lib/other.dart", Language::Dart, 1);
    assert!(visible(&member, None));
}
