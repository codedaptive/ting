use super::*;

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
