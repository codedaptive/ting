use super::*;

pub(super) fn zit_found_impact_json_marks_paths_and_edges() {
    let repo = fixture();
    let (text, value) = json_answer(&repo.project(), "crossTarget");
    let keys: Vec<_> = text
        .lines()
        .filter_map(|line| {
            line.strip_prefix("  \"")?
                .split_once('"')
                .map(|(key, _)| key)
        })
        .collect();
    assert_eq!(
        keys,
        [
            "symbol",
            "depth",
            "targets",
            "ambiguous",
            "aggregation",
            "filteredOut",
            "definitions",
            "nodeCount",
            "edgeCount",
            "affected",
            "completeness",
            "indexState"
        ]
    );
    assert!(text.starts_with("{\n") && text.ends_with("\n}"));
    assert_eq!(value["symbol"], "crossTarget");
    assert_eq!(value["depth"], 2);
    assert_eq!(value["ambiguous"], false);
    assert_eq!(value["aggregation"], "definition");
    let definition = &value["definitions"][0];
    let affected = definition["affected"].as_array().unwrap();
    let union = value["affected"].as_array().unwrap();
    for (name, uncertain) in [("crossCaller", true), ("localCaller", false)] {
        let entry = affected.iter().find(|entry| entry["name"] == name).unwrap();
        assert_eq!(entry["uncertainPath"], uncertain, "{name}");
        let union_entry = union.iter().find(|entry| entry["name"] == name).unwrap();
        assert_eq!(union_entry["uncertainPath"], uncertain, "{name}");
        assert!(union_entry.get("id").is_none());
        let edge = definition["edges"]
            .as_array()
            .unwrap()
            .iter()
            .find(|edge| edge["source"] == entry["id"])
            .unwrap();
        assert!(edge.get("provenance").is_some());
        if uncertain {
            assert_eq!(edge["confidence"], 0.9);
            assert_eq!(edge["nameOnly"], true);
        } else {
            assert!(edge.get("confidence").is_none());
            assert!(edge.get("nameOnly").is_none());
        }
    }
    assert_eq!(value["completeness"]["complete"], false);
    assert!(value["completeness"]["reasons"]
        .as_array()
        .unwrap()
        .contains(&json!({
            "kind": "name-only", "detail": "1 edge bound by name only"
        })));
    let state = value["indexState"].as_array().unwrap();
    assert!(!state.is_empty());
    assert!(state[0].get("folder").is_some());
    assert_eq!(state[0]["revision"], "fixture-revision");
    assert_eq!(
        state[0]["writes"],
        Store::open_writer(&database_path(repo.root()))
            .unwrap()
            .write_count()
            .unwrap()
    );
}
