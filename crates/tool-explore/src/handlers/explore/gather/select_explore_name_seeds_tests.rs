// codechi:test rit
use super::select_explore_name_seeds::select_explore_name_seeds;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use std::collections::HashSet;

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

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn rit_up_to_three_candidates_keep_their_order_and_the_first_plus_well_called_ones_form_the_tier() {
    let (a, b, c) = (
        func("a", "src/a.ts"),
        func("b", "src/b.ts"),
        func("c", "src/c.ts"),
    );
    let callers = ["c1", "c2", "c3", "c4"].map(|id| func(id, "src/callers.ts"));
    let mut nodes = vec![a.clone(), b.clone(), c.clone()];
    nodes.extend(callers.iter().cloned());
    let edges: Vec<Edge> = ["c1", "c2", "c3", "c4"]
        .iter()
        .map(|s| calls(s, "b"))
        .collect();
    let fixture = TestProject::with_rows("select-tier", &nodes, &edges, &[], false);
    let (picks, tier) = select_explore_name_seeds(&fixture.open(), vec![a, b, c], &[]);
    assert_eq!(ids(&picks), ["a", "b", "c"]);
    assert_eq!(tier, HashSet::from(["a".to_string(), "b".to_string()]));
}

#[test]
fn rit_more_than_three_candidates_keep_those_a_named_type_locates_at_most_four() {
    let fixture = TestProject::with_rows("select-located", &[], &[], &[], false);
    let project = fixture.open();
    let types = vec!["widget".to_string()];
    let mixed = vec![
        func("o1", "src/other/o1.ts"),
        func("w1", "src/widget/w1.ts"),
        func("o2", "src/other/o2.ts"),
        func("w2", "src/widget/w2.ts"),
        func("o3", "src/other/o3.ts"),
    ];
    let (picks, tier) = select_explore_name_seeds(&project, mixed, &types);
    assert_eq!(ids(&picks), ["w1", "w2"]);
    assert_eq!(tier, HashSet::from(["w1".to_string(), "w2".to_string()]));

    let many: Vec<Node> = (1..=6)
        .map(|i| func(&format!("w{i}"), &format!("src/widget/w{i}.ts")))
        .collect();
    let (picks, _) = select_explore_name_seeds(&project, many, &types);
    assert_eq!(ids(&picks), ["w1", "w2", "w3", "w4"]);
}

#[test]
fn rit_when_no_type_locates_a_candidate_the_first_one_alone_is_admitted() {
    let fixture = TestProject::with_rows("select-first", &[], &[], &[], false);
    let types = vec!["widget".to_string()];
    let others = vec![
        func("o1", "src/other/o1.ts"),
        func("o2", "src/other/o2.ts"),
        func("o3", "src/other/o3.ts"),
        func("o4", "src/other/o4.ts"),
    ];
    let (picks, tier) = select_explore_name_seeds(&fixture.open(), others, &types);
    assert_eq!(ids(&picks), ["o1"]);
    assert_eq!(tier, HashSet::from(["o1".to_string()]));
}
