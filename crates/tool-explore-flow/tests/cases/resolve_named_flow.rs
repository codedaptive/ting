use shared_model::{Edge, EdgeKind, Language, Node, NodeKind};
use tool_explore_flow::resolve_named_flow;

use graph_reader::contracts::rows::edge;
use shared_model::fixtures::node;

fn call_from_parse_to_emit(line: u32) -> Edge {
    edge("a:parse", "b:emit", EdgeKind::Calls, Some(line))
}

fn two_functions(label: &str, edges: &[Edge]) -> project_fake::FakeProject {
    let nodes = [("a:parse", "parse", "src/a.ts"), ("b:emit", "emit", "src/b.ts")].map(|(id, name, path)| {
        Node { end_line: 3, ..node(id, NodeKind::Function, name, name, path, Language::Typescript, 1) }
    });
    project_fake::FakeProject::with_rows(label, &graph_data::StoreBatch {
        nodes: &nodes, edges, ..Default::default()
    }).unwrap()
}

#[test]
fn a_single_token_names_nothing() {
    let store = two_functions("flow-single", &[call_from_parse_to_emit(2)]);
    let flow = resolve_named_flow(&store, "parse", None).expect("resolve");
    assert!(flow.named.is_empty());
    assert!(flow.chain.is_empty());
}

#[test]
fn two_named_symbols_chain_through_their_call_site() {
    let store = two_functions("flow-chain", &[call_from_parse_to_emit(2)]);
    let flow = resolve_named_flow(&store, "parse emit", None).expect("resolve");
    let chain: Vec<&str> = flow.chain.iter().map(|s| s.node.id.as_str()).collect();
    assert_eq!(chain, ["a:parse", "b:emit"]);
    assert_eq!(flow.call_sites.get("a:parse"), Some(&2));
}

#[test]
fn a_focus_that_excludes_the_callee_clears_the_chain_and_its_sites() {
    let store = two_functions("flow-focus", &[call_from_parse_to_emit(2)]);
    let prefixes = vec!["src/a.ts".to_string()];
    let flow = resolve_named_flow(&store, "parse emit", Some(prefixes.as_slice())).expect("resolve");
    let named: Vec<&str> = flow.named.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(named, ["a:parse"]);
    assert!(flow.chain.is_empty());
    assert!(flow.call_sites.is_empty());
}

#[test]
fn without_a_call_edge_the_names_do_not_chain() {
    let store = two_functions("flow-no-edge", &[]);
    let flow = resolve_named_flow(&store, "parse emit", None).expect("resolve");
    assert!(flow.chain.is_empty());
    assert!(flow.call_sites.is_empty());
}

#[test]
fn single_token_propagates_pending_errors() {
    use tool_protocol::ProjectHandle;
    let project = project_fake::FakeProject::new("/fixture");
    project.record_error(graph_data::GraphError::ReadOnly);
    assert!(resolve_named_flow(&project, "alpha", None).is_err());
}
