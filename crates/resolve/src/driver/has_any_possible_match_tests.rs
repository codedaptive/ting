// codechi:test rit
//! The name pre-filter: a name, or a part of it, must exist as a node name.

use super::has_any_possible_match::has_any_possible_match;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn ctx() -> ::resolve_base::context::MemoryContext {
    let n = |name: &str| {
        node(
            name,
            NodeKind::Function,
            name,
            name,
            "a.ts",
            Language::Typescript,
            1,
        )
    };
    context_of(vec![
        n("Widget"),
        n("save"),
        n("find"),
        n("drawer-menu.liquid"),
        n("lg"),
        n("log"),
    ])
}

#[test]
fn a_known_name_passes() {
    assert!(has_any_possible_match("save", &ctx()));
    assert!(!has_any_possible_match("nothing", &ctx()));
    assert!(!has_any_possible_match("", &ctx()));
}

#[test]
fn a_dotted_name_passes_on_its_receiver_member_capital_or_tail() {
    let c = ctx();
    assert!(has_any_possible_match("save.other", &c));
    assert!(has_any_possible_match("other.save", &c));
    assert!(has_any_possible_match("widget.zzz", &c));
    assert!(has_any_possible_match("com.example.foo.save", &c));
    assert!(!has_any_possible_match("a.b.c", &c));
}

#[test]
fn a_scoped_name_passes_on_receiver_member_or_last_segment() {
    let c = ctx();
    assert!(has_any_possible_match("Widget::zzz", &c));
    assert!(has_any_possible_match("db::profiles::find", &c));
    assert!(!has_any_possible_match("a::b::c", &c));
}

#[test]
fn single_colon_and_dollar_separators_pass_on_either_side() {
    let c = ctx();
    assert!(has_any_possible_match("lg:zzz", &c));
    assert!(has_any_possible_match("zzz$log", &c));
}

#[test]
fn a_path_passes_on_its_file_name() {
    assert!(has_any_possible_match(
        "snippets/drawer-menu.liquid",
        &ctx()
    ));
    assert!(!has_any_possible_match("snippets/other.liquid", &ctx()));
}
