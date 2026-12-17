// codechi:test rit
use super::explore_flow::ExploreFlow;
use super::flow_step::FlowStep;
use super::focus_named_flow::focus_named_flow;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use std::collections::HashSet;

fn parse_node() -> Node {
    node(
        "a:parse",
        NodeKind::Function,
        "src/a.ts",
        Language::Typescript,
    )
}

fn emit_node() -> Node {
    node(
        "b:emit",
        NodeKind::Function,
        "src/b.ts",
        Language::Typescript,
    )
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

/// A flow that names both symbols, chains parse to emit, and has both in one token's node list.
fn two_named_flow() -> ExploreFlow {
    let call = Edge {
        source: "a:parse".into(),
        target: "b:emit".into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: Some(2),
        column: None,
        provenance: None,
    };
    ExploreFlow {
        named: vec![parse_node(), emit_node()],
        unique_ids: HashSet::from(["a:parse".to_string(), "b:emit".to_string()]),
        token_nodes: vec![("parse".into(), vec!["a:parse".into(), "b:emit".into()])],
        chain: vec![
            FlowStep {
                node: parse_node(),
                edge: None,
            },
            FlowStep {
                node: emit_node(),
                edge: Some(call),
            },
        ],
        ..Default::default()
    }
}

#[test]
fn a_focus_that_leaves_the_chain_clears_it_and_trims_the_named_lists() {
    let mut flow = two_named_flow();
    let focus = vec!["src/a.ts".to_string()];
    focus_named_flow(&mut flow, Some(focus.as_slice()));
    assert_eq!(ids(&flow.named), ["a:parse"]);
    assert!(flow.chain.is_empty());
    assert_eq!(flow.token_nodes[0].1, ["a:parse"]);
    assert_eq!(flow.unique_ids, HashSet::from(["a:parse".to_string()]));
}

#[test]
fn a_focus_that_keeps_the_chain_keeps_it_as_stored_and_is_not_recomputed() {
    let mut flow = two_named_flow();
    flow.chain.truncate(1);
    let focus = vec!["src".to_string()];
    focus_named_flow(&mut flow, Some(focus.as_slice()));
    assert_eq!(flow.chain.len(), 1);
    assert_eq!(flow.chain[0].node.id, "a:parse");
    assert_eq!(ids(&flow.named), ["a:parse", "b:emit"]);
}

#[test]
fn without_a_focus_nothing_is_trimmed() {
    let mut flow = two_named_flow();
    focus_named_flow(&mut flow, None);
    assert_eq!(ids(&flow.named), ["a:parse", "b:emit"]);
    assert_eq!(flow.chain.len(), 2);
    assert_eq!(flow.token_nodes[0].1.len(), 2);
}
