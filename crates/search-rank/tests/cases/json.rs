//! The CLI row has nullable visibility, concrete flags and JavaScript numbers.
use search_api::SearchResult;
use crate::fixture::node;
use search_rank::{search_results_json};
use serde_json::Value;

#[test]
fn result_rows_keep_the_cli_shape_and_javascript_number_semantics() {
    let mut n = node("a", "line\n\"name\"", "a.rs");
    n.updated_at = 9_007_199_254_740_993;
    let json = search_results_json(&[
        SearchResult {
            node: n,
            score: f64::NAN,
        },
        SearchResult {
            node: node("b", "beta", "b.rs"),
            score: 1e-7,
        },
    ]);
    let rows: Value = serde_json::from_str(&json).unwrap();
    let first = &rows[0]["node"];
    assert_eq!(first["name"], "line\n\"name\"");
    assert_eq!(first.get("visibility"), Some(&Value::Null));
    assert_eq!(first["isExported"], false);
    assert!(first.get("signature").is_none());
    assert_eq!(first["updatedAt"], 9_007_199_254_740_992_i64);
    assert_eq!(rows[0].get("score"), Some(&Value::Null));
    assert_eq!(rows[1]["score"], 1e-7);
}
