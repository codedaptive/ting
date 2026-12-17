// codechi:test zut
use super::not_found;
use serde_json::json;

#[test]
fn zut_not_found() {
    // name, query, note, expected miss
    let cases = [
        (
            "note with no hint",
            "alpha",
            "Results aggregated across 2 matches.",
            json!({"candidates": [], "not_found": "No symbol named \"alpha\" in the index."}),
        ),
        (
            "note holding a hint",
            "alph",
            "Results aggregated. Did you mean: alpha, beta",
            json!({"candidates": [],
                "not_found": "No symbol named \"alph\" in the index. Did you mean: alpha, beta"}),
        ),
        (
            "empty note",
            "gamma",
            "",
            json!({"candidates": [], "not_found": "No symbol named \"gamma\" in the index."}),
        ),
    ];
    for (name, query, note, expected) in cases {
        assert_eq!(not_found(query, note), expected, "{name}");
    }
}
