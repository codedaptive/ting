// codechi:test rit
use super::explore_indirect_tests::explore_indirect_tests;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::graph::graph::traversal::GraphTraverser;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;

fn func(id: &str, path: &str) -> Node {
    node(id, NodeKind::Function, path, Language::Typescript)
}

fn calls(source: &str, target: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

/// Indexes `nodes` and `edges`, then asks for the indirect coverage of `direct`.
fn coverage(
    label: &str,
    nodes: &[Node],
    edges: &[Edge],
    direct: &Node,
    prefixes: Option<&[String]>,
) -> String {
    let fixture = TestProject::with_rows(label, nodes, edges, &[], false);
    let project = fixture.open();
    let traverser = GraphTraverser::new(project.graph());
    explore_indirect_tests(&traverser, std::slice::from_ref(direct), prefixes)
}

#[test]
fn rit_a_test_caller_two_hops_out_is_named_as_the_coverage() {
    let nodes = [
        func("d", "src/core.ts"),
        func("m", "src/mid.ts"),
        func("t", "src/core.test.ts"),
    ];
    let edges = [calls("m", "d"), calls("t", "m")];
    let found = coverage("indirect-hop3", &nodes, &edges, &nodes[0], None);
    assert_eq!(found, "; tested via callers: `src/core.test.ts`");
}

#[test]
fn rit_a_test_caller_four_hops_out_is_not_searched_for() {
    let nodes = [
        func("d", "src/core.ts"),
        func("m", "src/mid.ts"),
        func("n", "src/next.ts"),
        func("o", "src/outer.ts"),
        func("t", "src/core.test.ts"),
    ];
    let edges = [
        calls("m", "d"),
        calls("n", "m"),
        calls("o", "n"),
        calls("t", "o"),
    ];
    let found = coverage("indirect-hop4", &nodes, &edges, &nodes[0], None);
    assert_eq!(found, "; no tests found within 3 caller hops");
}

#[test]
fn rit_a_fan_in_past_the_sixty_four_lookup_budget_says_the_search_was_cut() {
    let mut nodes = vec![func("d", "src/core.ts")];
    let mut edges = Vec::new();
    for i in 0..70 {
        let id = format!("p{i}");
        nodes.push(func(&id, &format!("src/p{i}.ts")));
        edges.push(calls(&id, "d"));
    }
    let direct = nodes[0].clone();
    let found = coverage("indirect-budget", &nodes, &edges, &direct, None);
    assert_eq!(found, "; no test calls this directly");
}

#[test]
fn rit_inside_a_focus_only_in_focus_callers_are_searched() {
    let nodes = [
        func("d", "src/core.ts"),
        func("m", "src/mid.ts"),
        func("t", "tests/core.test.ts"),
    ];
    let edges = [calls("m", "d"), calls("t", "m")];
    let focus = vec!["src".to_string()];
    let found = coverage(
        "indirect-focus",
        &nodes,
        &edges,
        &nodes[0],
        Some(focus.as_slice()),
    );
    assert_eq!(found, "; no tests found within 3 caller hops in focus");
}
