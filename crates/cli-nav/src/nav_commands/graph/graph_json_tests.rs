// codechi:test rit
//! The fork's JSON answers at 4fdda779: callers/callees `codegraph.ts:2652-2691`. Key order is the fork's
//! object literal order; `file` and `note` are absent when undefined; `slice(0, limit)` and `total > limit` as
//! JavaScript does them; a NaN number is `null`.

use super::{graph_json, CollectedDefinition, GraphAnswer};
use ::shared::Edge;
use ::shared::Node;
use serde_json::{json, Value};

fn node(id: &str, path: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": "function", "name": id, "qualifiedName": format!("q.{id}"), "filePath": path,
        "language": "typescript", "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

fn edge(source: &str, target: &str, kind: &str) -> Edge {
    serde_json::from_value(json!({"source": source, "target": target, "kind": kind})).unwrap()
}

fn entry(group: Vec<Node>, nodes: Vec<Node>, edges: Vec<Edge>) -> CollectedDefinition {
    CollectedDefinition { group, nodes, edges, ..CollectedDefinition::default() }
}

/// `t` (in t.ts) called by `a` (calls and references) and `b` and `c` (calls).
fn callers_of_t() -> CollectedDefinition {
    entry(
        vec![node("t", "t.ts", 1)],
        vec![node("a", "a.ts", 2), node("b", "b.ts", 3), node("c", "c.ts", 4)],
        vec![edge("a", "t", "calls"), edge("a", "t", "references"), edge("b", "t", "calls"), edge("c", "t", "calls")],
    )
}

fn answer<'a>(command: &'a str, collected: Vec<CollectedDefinition>, union: CollectedDefinition, number: f64) -> GraphAnswer<'a> {
    GraphAnswer { command, symbol: "t", file: None, filtered_out: false, note: None, collected, union, number }
}

fn keys(value: &Value) -> Vec<&str> {
    value.as_object().unwrap().keys().map(String::as_str).collect()
}

/// A JSON number as its value, `None` for null: the printed spelling is `print_graph_json`'s, so here only the
/// JavaScript value matters, not whether serde holds it as an integer or a float.
fn number(value: &Value) -> Option<f64> {
    if value.is_null() {
        None
    } else {
        Some(value.as_f64().expect("a number"))
    }
}

fn ids(list: &Value) -> Vec<&str> {
    list.as_array().unwrap().iter().map(|n| n["name"].as_str().unwrap()).collect()
}

#[test]
fn one_definition_is_the_forks_object_key_for_key() {
    let out = graph_json(&answer("callers", vec![callers_of_t()], callers_of_t(), 20.0));
    assert_eq!(keys(&out), ["symbol", "targets", "ambiguous", "aggregation", "filteredOut", "definitions", "callers", "total", "limit", "truncated"]);
    assert_eq!(
        out["targets"],
        json!([{"name": "t", "kind": "function", "filePath": "t.ts", "startLine": 1, "id": "t", "qualifiedName": "q.t", "language": "typescript"}])
    );
    assert_eq!((&out["ambiguous"], &out["aggregation"], &out["filteredOut"]), (&json!(false), &json!("definition"), &json!(false)));
    let definition = &out["definitions"][0];
    assert_eq!(keys(definition), ["definition", "roots", "callers", "edges", "total", "limit", "truncated"]);
    assert_eq!(definition["roots"], json!(["t"]));
    assert_eq!(
        definition["callers"][0],
        json!({"id": "a", "name": "a", "kind": "function", "filePath": "a.ts", "startLine": 2, "relationships": ["calls", "references"], "lines": [], "recursive": false})
    );
    assert_eq!(keys(&definition["callers"][0]), ["id", "name", "kind", "filePath", "startLine", "relationships", "lines", "recursive"]);
    assert_eq!(keys(&out["callers"][0]), ["name", "kind", "filePath", "startLine", "relationships", "lines", "recursive"]);
    assert_eq!(definition["edges"].as_array().unwrap().len(), 4);
    assert_eq!(keys(&definition["edges"][0]), ["source", "target", "kind", "provenance"]);
    assert_eq!((&definition["total"], number(&definition["limit"]), &definition["truncated"]), (&json!(3), Some(20.0), &json!(false)));
    // The union's entries carry no id.
    assert_eq!(
        out["callers"][0],
        json!({"name": "a", "kind": "function", "filePath": "a.ts", "startLine": 2, "relationships": ["calls", "references"], "lines": [], "recursive": false})
    );
    assert_eq!((&out["total"], number(&out["limit"]), &out["truncated"]), (&json!(3), Some(20.0), &json!(false)));
}

#[test]
fn a_file_and_its_note_sit_between_aggregation_and_definitions() {
    let mut answer = answer("callees", vec![callers_of_t()], callers_of_t(), 20.0);
    answer.file = Some("missing.ts");
    answer.filtered_out = true;
    answer.note = Some("no definition of \"t\" matches file \"missing.ts\" — showing all definitions instead.".into());
    let out = graph_json(&answer);
    assert_eq!(keys(&out), ["symbol", "targets", "ambiguous", "aggregation", "file", "filteredOut", "note", "definitions", "callees", "total", "limit", "truncated"]);
    assert_eq!((&out["file"], &out["filteredOut"]), (&json!("missing.ts"), &json!(true)));
}

#[test]
fn the_limit_slices_each_list_and_keeps_only_the_shown_nodes_edges() {
    let out = graph_json(&answer("callers", vec![callers_of_t()], callers_of_t(), 1.0));
    let definition = &out["definitions"][0];
    assert_eq!(ids(&definition["callers"]), ["a"]);
    assert_eq!(definition["edges"], json!([{"source": "a", "target": "t", "kind": "calls", "provenance": null}, {"source": "a", "target": "t", "kind": "references", "provenance": null}]));
    assert_eq!((&definition["total"], &definition["truncated"]), (&json!(3), &json!(true)));
    assert_eq!((ids(&out["callers"]), &out["truncated"]), (vec!["a"], &json!(true)));
}

#[test]
fn zero_negative_and_nan_limits_slice_and_compare_as_javascript_does() {
    for (limit, shown, printed, truncated) in [
        (0.0, vec![], Some(0.0), true),
        (-1.0, vec!["a", "b"], Some(-1.0), true),
        (-5.0, vec![], Some(-5.0), true),
        (f64::NAN, vec![], None, false),
        (f64::INFINITY, vec!["a", "b", "c"], None, false),
    ] {
        let out = graph_json(&answer("callers", vec![callers_of_t()], callers_of_t(), limit));
        let definition = &out["definitions"][0];
        assert_eq!(ids(&definition["callers"]), shown, "{limit}");
        assert_eq!(ids(&out["callers"]), shown, "{limit}");
        assert_eq!((number(&definition["limit"]), &definition["truncated"]), (printed, &json!(truncated)), "{limit}");
        assert_eq!((number(&out["limit"]), &out["truncated"]), (printed, &json!(truncated)), "{limit}");
    }
}

#[test]
fn several_definitions_are_a_union_with_every_target_listed() {
    let overloads = entry(vec![node("t", "t.ts", 1), node("t2", "t.ts", 5)], vec![node("a", "a.ts", 2)], vec![edge("a", "t", "calls")]);
    let other = entry(vec![node("u", "u.ts", 1)], vec![node("a", "a.ts", 2), node("d", "d.ts", 9)], vec![edge("a", "u", "imports"), edge("d", "u", "calls")]);
    let union = entry(vec![], vec![node("a", "a.ts", 2), node("d", "d.ts", 9)], vec![edge("a", "t", "calls"), edge("a", "u", "imports"), edge("d", "u", "calls")]);
    let out = graph_json(&answer("callers", vec![overloads, other], union, 20.0));
    assert_eq!((&out["ambiguous"], &out["aggregation"]), (&json!(true), &json!("union")));
    let targets: Vec<&str> = out["targets"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap()).collect();
    assert_eq!(targets, ["t", "t2", "u"]);
    assert_eq!(out["definitions"][0]["roots"], json!(["t", "t2"]));
    assert_eq!(ids(&out["callers"]), ["a", "d"]);
    // The union's relationships read every definition's edges.
    assert_eq!(out["callers"][0]["relationships"], json!(["calls", "imports"]));
    assert_eq!(out["definitions"][1]["callers"][0]["relationships"], json!(["imports"]));
    assert_eq!(out["total"], 2);
}

#[test]
fn rit_rows_show_uncapped_own_lines_and_union_recursion_without_edges() {
    let make_edge = |source: &str, target: &str, line: u32| -> Edge {
        serde_json::from_value(json!({"source": source, "target": target, "kind": "calls", "line": line})).unwrap()
    };
    let edges: Vec<Edge> = (1..=12).map(|line| make_edge("a", "t", line)).chain([make_edge("b", "t", 99)]).collect();
    let mut local = entry(vec![node("t", "t.ts", 1)], vec![node("a", "a.ts", 2), node("b", "b.ts", 3)], edges.clone());
    local.recursive.insert("a".into());
    let mut union = entry(vec![], local.nodes.clone(), edges);
    union.recursive.insert("b".into());
    let out = graph_json(&answer("callers", vec![local], union, 1.0));
    let row = &out["definitions"][0]["callers"][0];
    assert_eq!((&row["lines"], &row["recursive"]), (&json!((1..=12).collect::<Vec<_>>()), &json!(true)));
    assert!(row.get("edges").is_none());
    assert_eq!(out["definitions"][0]["edges"].as_array().unwrap().len(), 12);
    assert_eq!(out["callers"][0]["recursive"], false);
    assert!(out["callers"][0].get("edges").is_none());
}

#[test]
fn callees_definition_edges_always_include_null_provenance() {
    let local = entry(vec![node("t", "t.ts", 1)], vec![node("a", "a.ts", 2)], vec![edge("t", "a", "calls")]);
    let out = graph_json(&answer("callees", vec![local], CollectedDefinition::default(), 20.0));
    assert_eq!(out["definitions"][0]["edges"], json!([{"source": "t", "target": "a", "kind": "calls", "provenance": null}]));
}
