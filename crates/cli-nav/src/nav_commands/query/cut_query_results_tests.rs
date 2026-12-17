// codechi:test rit
use super::cut_query_results;
use ::search::search::rank::SearchResult;
use serde_json::json;

fn hits(count: usize) -> Vec<SearchResult> {
    (0..count)
        .map(|i| {
            let node = serde_json::from_value(json!({
                "id": format!("n{i}"), "kind": "function", "name": format!("n{i}"), "qualifiedName": format!("n{i}"),
                "filePath": "a.ts", "language": "typescript", "startLine": i + 1, "endLine": i + 1,
                "startColumn": 0, "endColumn": 0, "updatedAt": 0,
            }))
            .unwrap();
            SearchResult { node, score: 1.0 }
        })
        .collect()
}

fn cut(count: usize, limit: f64) -> (Vec<String>, bool) {
    let (kept, truncated) = cut_query_results(hits(count), limit);
    (kept.into_iter().map(|r| r.node.id).collect(), truncated)
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn more_hits_than_the_limit_are_cut_and_reported() {
    assert_eq!(cut(3, 2.0), (ids(&["n0", "n1"]), true));
    assert_eq!(cut(3, 3.0), (ids(&["n0", "n1", "n2"]), false));
    assert_eq!(cut(3, 10.0), (ids(&["n0", "n1", "n2"]), false));
    assert_eq!(cut(0, 10.0), (ids(&[]), false));
}

#[test]
fn zero_and_negative_limits_slice_and_compare_as_javascript_does() {
    // slice(0, 0) and slice(0, -0) are empty; 3 > 0 and 3 > -0.
    assert_eq!(cut(3, 0.0), (ids(&[]), true));
    assert_eq!(cut(3, -0.0), (ids(&[]), true));
    // slice(0, -1) drops the last; 3 > -1, and even 0 > -1.
    assert_eq!(cut(3, -1.0), (ids(&["n0", "n1"]), true));
    assert_eq!(cut(3, -5.0), (ids(&[]), true));
    assert_eq!(cut(0, -1.0), (ids(&[]), true));
    assert_eq!(cut(3, f64::NEG_INFINITY), (ids(&[]), true));
}

#[test]
fn nan_keeps_nothing_and_infinity_everything_and_neither_is_truncated() {
    assert_eq!(cut(3, f64::NAN), (ids(&[]), false));
    assert_eq!(cut(3, f64::INFINITY), (ids(&["n0", "n1", "n2"]), false));
}
