// codechi:test rit
use super::resolve_named_flow;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::project::test_project::TestProject;

fn func(id: &str, name: &str, path: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: path.into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 3,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn call_from_parse_to_emit(line: u32) -> Edge {
    Edge {
        source: "a:parse".into(),
        target: "b:emit".into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: Some(line),
        column: None,
        provenance: None,
    }
}

fn two_functions(label: &str, edges: &[Edge]) -> TestProject {
    let nodes = [
        func("a:parse", "parse", "src/a.ts"),
        func("b:emit", "emit", "src/b.ts"),
    ];
    TestProject::with_rows(label, &nodes, edges, &[], false)
}

#[test]
fn a_single_token_names_nothing() {
    let store = two_functions("flow-single", &[call_from_parse_to_emit(2)]);
    let flow = resolve_named_flow(&store.open(), "parse", None).expect("resolve");
    assert!(flow.named.is_empty());
    assert!(flow.chain.is_empty());
}

#[test]
fn rit_two_named_symbols_chain_through_their_call_site() {
    let store = two_functions("flow-chain", &[call_from_parse_to_emit(2)]);
    let flow = resolve_named_flow(&store.open(), "parse emit", None).expect("resolve");
    let chain: Vec<&str> = flow.chain.iter().map(|s| s.node.id.as_str()).collect();
    assert_eq!(chain, ["a:parse", "b:emit"]);
    assert_eq!(flow.call_sites.get("a:parse"), Some(&2));
}

#[test]
fn rit_a_focus_that_excludes_the_callee_clears_the_chain_and_its_sites() {
    let store = two_functions("flow-focus", &[call_from_parse_to_emit(2)]);
    let prefixes = vec!["src/a.ts".to_string()];
    let flow = resolve_named_flow(&store.open(), "parse emit", Some(prefixes.as_slice()))
        .expect("resolve");
    let named: Vec<&str> = flow.named.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(named, ["a:parse"]);
    assert!(flow.chain.is_empty());
    assert!(flow.call_sites.is_empty());
}

#[test]
fn rit_without_a_call_edge_the_names_do_not_chain() {
    let store = two_functions("flow-no-edge", &[]);
    let flow = resolve_named_flow(&store.open(), "parse emit", None).expect("resolve");
    assert!(flow.chain.is_empty());
    assert!(flow.call_sites.is_empty());
}
