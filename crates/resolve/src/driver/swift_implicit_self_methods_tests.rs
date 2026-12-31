// codechi:test rit
//! Swift implicit self (fork `name-matcher.ts:1623-1650`): methods of the enclosing type only, free functions kept.

use super::swift_implicit_self_methods::swift_implicit_self_methods;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn swift(id: &str, kind: NodeKind, qualified: &str) -> Node {
    node(id, kind, "x", qualified, "a.swift", Language::Swift, 1)
}

fn kept(from_qualified: Option<&str>, candidates: Vec<Node>) -> Vec<String> {
    let r = uref("from", "x", ReferenceKind::FunctionRef, "a.swift", Language::Swift, 1);
    let mut nodes = candidates.clone();
    if let Some(q) = from_qualified {
        nodes.push(swift("from", NodeKind::Method, q));
    }
    swift_implicit_self_methods(candidates, &r, &context_of(nodes))
        .into_iter()
        .map(|n| n.id)
        .collect()
}

#[test]
fn same_scope_method_is_kept_and_other_scope_dropped() {
    let candidates = vec![
        swift("mine", NodeKind::Method, "Panel::x"),
        swift("theirs", NodeKind::Method, "Other::x"),
    ];
    assert_eq!(kept(Some("Panel::wire"), candidates), vec!["mine"]);
}

#[test]
fn suffix_scopes_match_either_way() {
    let candidates = vec![
        swift("short", NodeKind::Method, "Holder::x"),
        swift("long", NodeKind::Method, "Outer::Module::Holder::x"),
        swift("partial", NodeKind::Method, "XHolder::x"),
    ];
    assert_eq!(kept(Some("Module::Holder::wire"), candidates), vec!["short", "long"]);
}

#[test]
fn leading_separator_gives_no_scope() {
    // `::wire` has its last `::` at index 0: no implicit-self scope, so the method goes.
    let candidates = vec![swift("m", NodeKind::Method, "Panel::x")];
    assert_eq!(kept(Some("::wire"), candidates), Vec::<String>::new());
}

#[test]
fn without_from_scope_methods_go_and_functions_stay() {
    let candidates = || {
        vec![
            swift("method", NodeKind::Method, "Panel::x"),
            swift("function", NodeKind::Function, "x"),
        ]
    };
    assert_eq!(kept(Some("wire"), candidates()), vec!["function"]);
    assert_eq!(kept(None, candidates()), vec!["function"]);
}

#[test]
fn method_without_scope_is_dropped() {
    let candidates = vec![swift("bare", NodeKind::Method, "x")];
    assert_eq!(kept(Some("Panel::wire"), candidates), Vec::<String>::new());
}
