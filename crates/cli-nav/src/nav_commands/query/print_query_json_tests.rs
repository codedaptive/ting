// codechi:test rit
//! `search --json` (SPEC-ting-server rule 53): one object whose `results` member is the tools' array, entries
//! unchanged, then the members given, in order; a cut is reported on stderr.

use super::print_query_json;
use ::search::search::rank::SearchResult;
use serde_json::{json, Map, Value};

fn hit(id: &str, score: f64) -> SearchResult {
    let node = serde_json::from_value(json!({
        "id": id, "kind": "function", "name": id, "qualifiedName": id, "filePath": "a.ts",
        "language": "typescript", "startLine": 3, "endLine": 4, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap();
    SearchResult { node, score }
}

/// The members of a finished index of one layer that recorded revision `abc` at write 4.
fn finished() -> Value {
    json!({"indexState": [{"folder": "/repo", "revision": "abc", "writes": 4}]})
}

fn print(results: &[SearchResult], members: Value, truncated: bool, limit: f64) -> (String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let members: Map<String, Value> = members.as_object().unwrap().clone();
    print_query_json(results, members, truncated, limit, &mut out, &mut err).unwrap();
    (String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn rit_the_answer_is_one_object_of_the_results_in_order_then_the_state_members() {
    let (out, err) = print(&[hit("one", 12.5), hit("two", 3.25)], finished(), false, 10.0);
    assert!(out.starts_with("{\n  \"results\": [\n    {\n      \"node\": {\n        \"id\": \"one\",\n"), "{out}");
    assert!(out.ends_with("  ],\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ]\n}\n"), "{out}");
    let parsed: Value = serde_json::from_str(&out).unwrap();
    let list = parsed["results"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    for (entry, (id, score)) in list.iter().zip([("one", 12.5), ("two", 3.25)]) {
        assert_eq!(entry["node"]["id"], id);
        assert_eq!(entry["score"], score);
    }
    assert_eq!(err, "");
    let incomplete = json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": "the index's last build or sync did not finish, and a sync is finishing it"}]});
    let rows: [(&str, Value, &[&str]); 3] = [
        ("finished", finished(), &["results", "indexState"]),
        ("unfinished", json!({"completeness": incomplete, "indexState": []}), &["results", "completeness", "indexState"]),
        ("stale", json!({"indexState": [], "staleFiles": ["a.ts"]}), &["results", "indexState", "staleFiles"]),
    ];
    for (name, members, keys) in rows {
        let parsed: Value = serde_json::from_str(&print(&[hit("one", 1.0)], members.clone(), false, 10.0).0).unwrap();
        assert_eq!(parsed.as_object().unwrap().keys().collect::<Vec<_>>(), keys, "{name}");
        for key in &keys[1..] {
            assert_eq!(parsed[key], members[key], "{name}: {key}");
        }
    }
}

#[test]
fn rit_no_results_is_an_empty_array() {
    let expected = "{\n  \"results\": [],\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ]\n}\n";
    assert_eq!(print(&[], finished(), false, 10.0), (expected.to_string(), String::new()));
}

#[test]
fn rit_a_cut_is_reported_on_stderr_with_the_limit_as_javascript_prints_it() {
    let (out, err) = print(&[hit("one", 1.0)], finished(), true, 1.0);
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap()["results"].as_array().unwrap().len(), 1);
    assert_eq!(err, "Results truncated at 1; pass --limit to widen.\n");
    for (limit, text) in [(0.0, "0"), (-0.0, "0"), (-1.0, "-1"), (-1e21, "-1e+21")] {
        assert_eq!(print(&[], finished(), true, limit).1, format!("Results truncated at {text}; pass --limit to widen.\n"), "{limit}");
    }
}
