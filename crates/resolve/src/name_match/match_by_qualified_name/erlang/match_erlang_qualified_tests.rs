// codechi:test rit
use super::match_erlang_qualified::match_erlang_qualified;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn function(id: &str, qualified: &str) -> Node {
    node(
        id,
        NodeKind::Function,
        "f",
        qualified,
        "src/m.erl",
        Language::Erlang,
        1,
    )
}

fn pick(name: &str, language: Language, nodes: Vec<Node>) -> Option<(String, f64, ResolvedBy)> {
    let r = uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        "src/main.erl",
        language,
        1,
    );
    match_erlang_qualified(&r, nodes).map(|m| (m.target_node_id, m.confidence, m.resolved_by))
}

// Fork name-matcher.ts:15299-15304.
#[test]
fn explicit_arity_that_missed_exact_lookup_never_guesses_sibling() {
    assert_eq!(
        pick("m::f/2", Language::Erlang, vec![function("one", "m::f/1")]),
        None
    );
}

// Fork name-matcher.ts:15305-15320.
#[test]
fn arityless_qualified_name_resolves_its_only_arity() {
    let nodes = vec![function("other", "other::f/2"), function("one", "m::f/1")];
    assert_eq!(
        pick("m::f", Language::Erlang, nodes),
        Some(("one".into(), 0.85, ResolvedBy::QualifiedName))
    );
}

// Fork name-matcher.ts:15305-15322.
#[test]
fn arityless_qualified_name_rejects_ambiguous_arities() {
    assert_eq!(
        pick(
            "m::f",
            Language::Erlang,
            vec![function("one", "m::f/1"), function("two", "m::f/2")]
        ),
        None
    );
}

// Fork name-matcher.ts:15309-15313.
#[test]
fn arityless_qualified_name_requires_one_to_three_decimal_suffix() {
    for qualified in ["m::f/1234", "m::f/", "m::f/x", "m::f/١", "m::ff/1"] {
        assert_eq!(
            pick("m::f", Language::Erlang, vec![function("bad", qualified)]),
            None
        );
    }
}

// Fork name-matcher.ts:15299.
#[test]
fn qualified_rule_does_not_apply_to_other_languages_or_bare_names() {
    assert_eq!(
        pick("m::f", Language::Python, vec![function("one", "m::f/1")]),
        None
    );
    assert_eq!(
        pick("f", Language::Erlang, vec![function("one", "f/1")]),
        None
    );
}
