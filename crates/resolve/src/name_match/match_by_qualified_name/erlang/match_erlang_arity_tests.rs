// codechi:test rit
use super::match_erlang_arity::match_erlang_arity;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn function(id: &str, qualified: &str, file: &str) -> Node {
    node(
        id,
        NodeKind::Function,
        "f",
        qualified,
        file,
        Language::Erlang,
        1,
    )
}

fn pick(
    file: &str,
    arity: &str,
    nodes: Vec<Node>,
    source: Option<&str>,
) -> Option<(String, f64, ResolvedBy)> {
    let mut ctx = context_of(nodes);
    if let Some(source) = source {
        ctx.add_file(file, source);
    }
    let r = uref(
        "caller",
        &format!("f/{arity}"),
        EdgeKind::Calls.into(),
        file,
        Language::Erlang,
        5,
    );
    match_erlang_arity(&r, "f", arity, &ctx)
        .map(|m| (m.target_node_id, m.confidence, m.resolved_by))
}

// Fork name-matcher.ts:32741-32744.
#[test]
fn local_exact_arity_wins_before_import_and_other_candidates() {
    let nodes = vec![
        function("other", "other::f/2", "src/other.erl"),
        function("local", "main::f/2", "src/main.erl"),
    ];
    assert_eq!(
        pick("src/main.erl", "2", nodes, Some("-import(other, [f/2]).")),
        Some(("local".into(), 0.95, ResolvedBy::ExactMatch))
    );
}

// Fork name-matcher.ts:32733-32739.
#[test]
fn wrong_arity_and_longer_suffix_are_refused() {
    assert_eq!(
        pick(
            "src/main.erl",
            "2",
            vec![function("one", "main::f/1", "src/main.erl")],
            None
        ),
        None
    );
    assert_eq!(
        pick(
            "src/main.erl",
            "1",
            vec![function("eleven", "main::f/11", "src/main.erl")],
            None
        ),
        None
    );
}

// Fork name-matcher.ts:32735-32739.
#[test]
fn candidates_must_be_erlang_functions() {
    let wrong_language = node(
        "py",
        NodeKind::Function,
        "f",
        "main::f/2",
        "src/main.erl",
        Language::Python,
        1,
    );
    let wrong_kind = node(
        "class",
        NodeKind::Class,
        "f",
        "main::f/2",
        "src/main.erl",
        Language::Erlang,
        1,
    );
    assert_eq!(
        pick("src/main.erl", "2", vec![wrong_language, wrong_kind], None),
        None
    );
}

// Fork name-matcher.ts:32749-32752.
#[test]
fn imported_module_selects_its_function() {
    let nodes = vec![
        function("other", "other::f/2", "src/other.erl"),
        function("wanted", "wanted::f/2", "src/wanted.erl"),
    ];
    assert_eq!(
        pick("src/main.erl", "2", nodes, Some("-import(wanted, [f/2]).")),
        Some(("wanted".into(), 0.9, ResolvedBy::ExactMatch))
    );
}

// Fork name-matcher.ts:32749-32752.
#[test]
fn missing_imported_function_never_falls_back_to_another_module() {
    let nodes = vec![function("other", "other::f/2", "src/other.hrl")];
    assert_eq!(
        pick("src/main.erl", "2", nodes, Some("-import(wanted, [f/2]).")),
        None
    );
}

// Fork name-matcher.ts:32754-32760.
#[test]
fn cross_file_erl_candidate_is_not_a_bare_call_target() {
    assert_eq!(
        pick(
            "src/main.erl",
            "2",
            vec![function("other", "other::f/2", "src/other.erl")],
            None
        ),
        None
    );
}

// Fork name-matcher.ts:32754-32760.
#[test]
fn single_header_candidate_is_selected() {
    assert_eq!(
        pick(
            "src/main.erl",
            "2",
            vec![function("header", "header::f/2", "include/a.hrl")],
            None
        ),
        Some(("header".into(), 0.8, ResolvedBy::ExactMatch))
    );
}

// Fork name-matcher.ts:32762-32769.
#[test]
fn multiple_headers_choose_best_at_near_confidence() {
    let nodes = vec![
        function("far", "far::f/2", "other/a.hrl"),
        function("near", "near::f/2", "src/app/a.hrl"),
    ];
    assert_eq!(
        pick("src/app/main.erl", "2", nodes, None),
        Some(("near".into(), 0.7, ResolvedBy::ExactMatch))
    );
}

// Fork name-matcher.ts:32762-32769.
#[test]
fn multiple_headers_choose_best_at_far_confidence() {
    let nodes = vec![
        function("far", "far::f/2", "other/a.hrl"),
        function("near", "near::f/2", "src/a.hrl"),
    ];
    assert_eq!(
        pick("src/app/main.erl", "2", nodes, None),
        Some(("near".into(), 0.4, ResolvedBy::ExactMatch))
    );
}

// Fork name-matcher.ts:32754-32760.
#[test]
fn header_reference_can_choose_a_single_erl_candidate() {
    assert_eq!(
        pick(
            "include/main.hrl",
            "2",
            vec![function("other", "other::f/2", "src/other.erl")],
            None
        ),
        Some(("other".into(), 0.8, ResolvedBy::ExactMatch))
    );
}
