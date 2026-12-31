// codechi:test rit
//! `CollectedDefinition` as the answers read it: `group` is the definition's overloads, its first the one described
//! and all of them its roots; `nodes` the results in the order shown; `edges` what the relationships and the edge
//! lists come from. The default has no group and cannot be shown as a definition. A definition with a group and no
//! results has an empty JSON result list; the single-definition callers and callees text says nothing was found.

use super::{graph_json, print_graph_text, CollectedDefinition, GraphAnswer};
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::Edge;
use ::shared::Node;
use serde_json::json;

fn node(id: &str, path: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "function", "name": id, "qualifiedName": "", "filePath": path,
        "language": "java", "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

fn edge(source: &str, target: &str, kind: &str) -> Edge {
    serde_json::from_value(json!({"source": source, "target": target, "kind": kind})).unwrap()
}

fn answer(command: &str, entry: CollectedDefinition) -> GraphAnswer<'_> {
    GraphAnswer { command, symbol: "t", file: None, filtered_out: false, note: None, collected: vec![entry], union: CollectedDefinition::default(), number: 20.0 }
}

fn overloads() -> CollectedDefinition {
    CollectedDefinition {
        group: vec![node("t2", "T.java", 9), node("t1", "T.java", 4)],
        nodes: vec![node("z", "Z.java", 1), node("a", "A.java", 2)],
        edges: vec![edge("z", "t2", "calls"), edge("a", "t1", "references")],
        ..CollectedDefinition::default()
    }
}

#[test]
fn the_default_is_an_empty_definition() {
    let empty = CollectedDefinition::default();
    assert!(empty.group.is_empty() && empty.nodes.is_empty() && empty.edges.is_empty());
}

#[test]
fn the_first_of_the_group_is_described_and_every_member_is_a_root() {
    let out = graph_json(&answer("callers", overloads()));
    let definition = &out["definitions"][0];
    assert_eq!((&definition["definition"]["id"], &definition["definition"]["startLine"]), (&json!("t2"), &json!(9)));
    assert_eq!(definition["roots"], json!(["t2", "t1"]));
    let mut text = Vec::new();
    print_graph_text(&answer("callers", overloads()), &G, &mut text).unwrap();
    assert!(String::from_utf8(text).unwrap().contains("\nfunction t2 (java) — T.java:9\n"));
}

#[test]
fn nodes_are_shown_in_their_order_and_edges_give_the_relationships() {
    let out = graph_json(&answer("callers", overloads()));
    let listed: Vec<&str> = out["definitions"][0]["callers"].as_array().unwrap().iter().map(|n| n["id"].as_str().unwrap()).collect();
    assert_eq!(listed, ["z", "a"]);
    assert_eq!(out["definitions"][0]["callers"][1]["relationships"], json!(["references"]));
    assert_eq!(out["definitions"][0]["edges"].as_array().unwrap().len(), 2);
}

#[test]
fn an_empty_definition_shows_nothing_found() {
    let lonely = CollectedDefinition { group: vec![node("t", "T.java", 1)], ..CollectedDefinition::default() };
    let out = graph_json(&answer("callees", lonely));
    assert_eq!((&out["definitions"][0]["callees"], &out["definitions"][0]["total"]), (&json!([]), &json!(0)));
    let lonely = CollectedDefinition { group: vec![node("t", "T.java", 1)], ..CollectedDefinition::default() };
    let mut text = Vec::new();
    print_graph_text(&answer("callees", lonely), &G, &mut text).unwrap();
    assert!(String::from_utf8(text).unwrap().ends_with(&format!("{} No callees found in the index for \"t\"\n", G.info)));
}
