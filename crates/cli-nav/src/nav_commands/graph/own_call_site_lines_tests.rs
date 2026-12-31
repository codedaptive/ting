// codechi:test rit
use super::own_call_site_lines::own_call_site_lines;
use ::shared::Edge;
use serde_json::json;

fn edge(source: &str, target: &str, line: Option<u32>) -> Edge {
    serde_json::from_value(json!({"source": source, "target": target, "kind": "calls", "line": line})).unwrap()
}

#[test]
fn rit_callers_select_source_and_sort_deduplicate_positive_lines() {
    let edges = vec![edge("a", "t", Some(14)), edge("a", "t", Some(9)), edge("a", "u", Some(9)), edge("a", "t", Some(0)), edge("a", "t", None), edge("b", "a", Some(10))];
    assert_eq!(own_call_site_lines("callers", &edges, "a"), [9, 14]);
}

#[test]
fn rit_callees_select_target_and_ignore_other_rows() {
    let edges = vec![edge("a", "t", Some(14)), edge("b", "t", Some(9)), edge("t", "u", Some(5))];
    assert_eq!(own_call_site_lines("callees", &edges, "t"), [9, 14]);
    assert!(own_call_site_lines("callees", &edges, "missing").is_empty());
}
