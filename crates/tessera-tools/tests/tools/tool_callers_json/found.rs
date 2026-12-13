use super::*;

pub(super) fn zit_found_callers_json_has_callers_and_edges() {
    let repo = fixture();
    let (text, value) = json_answer(&repo.project(), json!({"symbol": "crossTarget", "format": "json"}));
    let keys: Vec<_> = text.lines().filter_map(|line| {
        line.strip_prefix("  \"")?.split_once('"').map(|(key, _)| key)
    }).collect();
    assert_eq!(keys, ["symbol", "targets", "ambiguous", "aggregation", "filteredOut", "definitions", "callers", "total", "limit", "truncated", "completeness", "indexState"]);
    assert!(text.starts_with("{\n") && text.ends_with("\n}"));
    assert_eq!(value["symbol"], "crossTarget");
    assert_eq!(value["ambiguous"], false);
    assert_eq!(value["aggregation"], "definition");
    assert_eq!(value["total"], 2);
    assert_eq!(value["limit"], json!(20));
    assert!(text.lines().any(|line| line == "  \"limit\": 20,"));
    assert_eq!(value["truncated"], false);
    let definition = &value["definitions"][0];
    let callers = definition["callers"].as_array().unwrap();
    let union = value["callers"].as_array().unwrap();
    assert_eq!(callers.len(), 2);
    assert_eq!(union.len(), 2);
    assert_eq!(definition["total"], 2);
    assert_eq!(definition["limit"], 20);
    assert_eq!(definition["truncated"], false);
    for name in ["crossCaller", "localCaller"] {
        let entry = callers.iter().find(|entry| entry["name"] == name).unwrap();
        assert!(entry["id"].is_string());
        assert_eq!(entry["relationships"], json!(["calls"]));
        assert!(!entry["lines"].as_array().unwrap().is_empty());
        assert_eq!(entry["recursive"], false);
        let union_entry = union.iter().find(|entry| entry["name"] == name).unwrap();
        assert!(union_entry.get("id").is_none());
        let edge = definition["edges"].as_array().unwrap().iter().find(|edge| edge["source"] == entry["id"]).unwrap();
        assert!(edge.get("provenance").is_some());
    }
    for edge in definition["edges"].as_array().unwrap() {
        assert!(edge.get("provenance").is_some());
        assert!(edge.get("confidence").is_none());
        assert!(edge.get("nameOnly").is_none());
    }
    assert_eq!(value["completeness"], json!({"complete": false, "reasons": [{"kind": "name-only", "detail": "1 edge bound by name only"}]}));
    let state = value["indexState"].as_array().unwrap();
    assert!(!state.is_empty());
    assert!(state[0].get("folder").is_some());
    assert_eq!(state[0]["revision"], "fixture-revision");
    assert_eq!(state[0]["writes"], Store::open_writer(&database_path(repo.root())).unwrap().write_count().unwrap());
}
