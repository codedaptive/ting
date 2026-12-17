//! Exact-name matching: eligibility filters, the single-candidate confidences, ranking and the ceiling.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_exact::match_by_exact_name;
use resolve_go_memo::GoMemo;
use resolve_name_memo::ExactNameMemo;

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 5)
}

fn func(id: &str, name: &str, file: &str, language: Language, line: u32) -> Node {
    node(
        id,
        NodeKind::Function,
        name,
        &format!("{file}::{name}"),
        file,
        language,
        line,
    )
}

fn target(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    match_by_exact_name(r, &context_of(nodes), &[], &ExactNameMemo::default(), &GoMemo::default()).map(|m| {
        assert_eq!(m.resolved_by, ResolvedBy::ExactMatch);
        (m.target_node_id, m.confidence)
    })
}

#[test]
fn a_same_file_definition_among_several_gets_point_nine() {
    let nodes = vec![
        func("far", "go", "z/other.py", Language::Python, 1),
        func("own", "go", "a/me.py", Language::Python, 1),
    ];
    assert_eq!(
        target(&call("go", "a/me.py", Language::Python), nodes),
        Some(("own".into(), 0.9))
    );
}

#[test]
fn the_callers_own_copy_gets_point_eight() {
    let mk = |id: &str, file: &str| {
        node(
            id,
            NodeKind::Function,
            "go",
            "flymod::go",
            file,
            Language::C,
            1,
        )
    };
    let nodes = vec![mk("a", "p/q/r/s/t/u/v0/m.c"), mk("b", "p/q/r/s/t/u/v1/m.c")];
    assert_eq!(
        target(&call("go", "p/q/r/s/t/u/v1/main.c", Language::C), nodes),
        Some(("b".into(), 0.8))
    );
}

#[test]
fn a_near_directory_gets_point_seven_and_a_far_one_point_four() {
    let near = vec![
        func("a", "go", "apps/a/s.py", Language::Python, 1),
        func("b", "go", "apps/b/s.py", Language::Python, 1),
    ];
    let (_, confidence) = target(&call("go", "apps/a/h.py", Language::Python), near).unwrap();
    assert_eq!(confidence, 0.7);
    let far = vec![
        func("a", "go", "x/s.py", Language::Python, 1),
        func("b", "go", "y/s.py", Language::Python, 1),
    ];
    let (_, confidence) = target(&call("go", "q/h.py", Language::Python), far).unwrap();
    assert_eq!(confidence, 0.4);
}

#[test]
fn more_candidates_than_the_ceiling_decline() {
    let many = |n: usize| {
        (0..n)
            .map(|i| {
                func(
                    &format!("m{i}"),
                    "render",
                    &format!("t/w{i}.js"),
                    Language::Javascript,
                    1,
                )
            })
            .collect()
    };
    assert_eq!(
        target(
            &call("render", "t/caller.js", Language::Javascript),
            many(501)
        ),
        None
    );
    assert!(target(
        &call("render", "t/caller.js", Language::Javascript),
        many(500)
    )
    .is_some());
}
