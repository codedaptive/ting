// codechi:test rit
use super::rank_query_results;
use ::search::search::rank::SearchResult;
use serde_json::json;

fn hit(name: &str, path: &str, score: f64) -> SearchResult {
    let node = serde_json::from_value(json!({
        "id": name, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
        "language": "go", "startLine": 1, "endLine": 2, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap();
    SearchResult { node, score }
}

fn names(results: &[SearchResult]) -> Vec<&str> {
    results.iter().map(|r| r.node.name.as_str()).collect()
}

#[test]
fn generated_files_go_last_and_the_search_order_holds_otherwise() {
    let hits = vec![
        hit("a", "api/a.pb.go", 9.0),
        hit("b", "api/b.go", 8.0),
        hit("c", "api/c.pb.go", 7.0),
        hit("d", "api/d.go", 6.0),
        hit("e", "api/e.go", 5.0),
    ];
    let ranked = rank_query_results(hits, &|path: &str| path.ends_with(".pb.go"));
    assert_eq!(names(&ranked), vec!["b", "d", "e", "a", "c"]);
}

#[test]
fn with_nothing_generated_or_everything_the_order_is_unchanged() {
    let hits = vec![hit("x", "x.go", 1.0), hit("y", "y.go", 3.0), hit("z", "z.go", 2.0)];
    assert_eq!(names(&rank_query_results(hits.clone(), &|_: &str| false)), vec!["x", "y", "z"]);
    assert_eq!(names(&rank_query_results(hits, &|_: &str| true)), vec!["x", "y", "z"]);
    assert!(rank_query_results(Vec::new(), &|_: &str| true).is_empty());
}
