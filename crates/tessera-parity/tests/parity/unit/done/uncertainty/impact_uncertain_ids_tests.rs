use std::collections::HashSet;

use serde_json::json;

use crate::done::uncertainty::impact_uncertain_ids;

/// Rule 49: an entry reached only through marked edges is the one marked. Root r is called by a unmarked and by b
/// name-only; c calls b unmarked, so c too is reached only through b's mark; r contains m (unmarked); d calls m
/// name-only but also calls r unmarked, so d is reached unmarked.
fn zut_impact_uncertain_ids() {
    let calls = |source: &str, target: &str, marked: bool| {
        let mut edge = json!({"source": source, "target": target, "kind": "calls"});
        if marked {
            edge["confidence"] = json!(0.7);
            edge["nameOnly"] = json!(true);
        }
        edge
    };
    let entries = |ids: &[&str]| ids.iter().map(|id| json!({"id": id})).collect::<Vec<_>>();
    let definition = json!({
        "roots": ["r"],
        "edges": [
            calls("a", "r", false), calls("b", "r", true), calls("c", "b", false),
            {"source": "r", "target": "m", "kind": "contains"},
            calls("d", "m", true), calls("d", "r", false),
        ],
        "affected": entries(&["r", "a", "b", "c", "m", "d"]),
    });
    let set = |ids: &[&str]| Some(ids.iter().map(|id| id.to_string()).collect::<HashSet<_>>());
    for (case, value, want) in [
        ("b and c are reached only through b's marked edge", definition, set(&["b", "c"])),
        ("no edges: every entry but the root", json!({"roots": ["r"], "edges": [], "affected": entries(&["r", "x"])}), set(&["x"])),
        ("no roots array", json!({"edges": [], "affected": []}), None),
    ] {
        assert_eq!(impact_uncertain_ids(&value), want, "{case}");
    }
}

case_table! {
    zut_impact_uncertain_ids,
}
