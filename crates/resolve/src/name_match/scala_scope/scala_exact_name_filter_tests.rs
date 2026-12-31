// codechi:test rit
//! Fork `name-matcher.ts:14566, 14578`: the Scala filter applies to bare Scala calls only.

use crate::name_match::ExactNameMemo;
use super::scala_exact_name_filter::scala_exact_name_filter;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn applies(name: &str, kind: EdgeKind, language: Language) -> bool {
    let ctx = MemoryContext::default();
    let r = uref("caller", name, kind.into(), "main.scala", language, 1);
    let memo = ExactNameMemo::default();
    let filter = scala_exact_name_filter(&r, &ctx, &memo);
    filter.is_some()
}

#[test]
fn applies_to_a_bare_scala_call() {
    assert!(applies("helper", EdgeKind::Calls, Language::Scala));
    assert!(applies("$init_1", EdgeKind::Calls, Language::Scala));
}

#[test]
fn does_not_apply_to_other_kinds_languages_or_names() {
    assert!(!applies("helper", EdgeKind::References, Language::Scala));
    assert!(!applies("helper", EdgeKind::Calls, Language::Kotlin));
    assert!(!applies("Foo.helper", EdgeKind::Calls, Language::Scala));
    assert!(!applies("1helper", EdgeKind::Calls, Language::Scala));
    assert!(!applies("+", EdgeKind::Calls, Language::Scala));
}

#[test]
fn the_predicate_drops_an_out_of_scope_member_and_keeps_an_imported_one() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", "import Utils.bar\nclass B {\n  def run() = bar()\n}\n");
    ctx.add_node(node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 2));
    let r = uref("caller", "bar", EdgeKind::Calls.into(), "main.scala", Language::Scala, 3);
    let memo = ExactNameMemo::default();
    let Some(keep) = scala_exact_name_filter(&r, &ctx, &memo) else {
        panic!("a bare Scala call is filtered");
    };
    let utils = node("u", NodeKind::Method, "bar", "Utils::bar", "utils.scala", Language::Scala, 2);
    let other = node("o", NodeKind::Method, "bar", "Other::bar", "other.scala", Language::Scala, 2);
    assert_eq!((keep(&utils), keep(&other)), (true, false));
}
