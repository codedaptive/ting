// codechi:test zut
use crate::done::overlay::strip_index_state;

#[test]
fn zut_strip_index_state() {
    let one = "{\"edges\":[],\"indexState\":[{\"folder\":\"/fresh\",\"revision\":\"a\",\"writes\":1}]}\n--- exit 0 ---\n";
    let two = "{\"edges\":[],\"indexState\":[{\"folder\":\"/wt\",\"revision\":\"b\",\"writes\":2},{\"folder\":\"/base\",\"revision\":\"c\",\"writes\":3}]}\n--- exit 0 ---\n";
    let complete = "{\"completeness\":{\"complete\":true,\"reasons\":[]},\"indexState\":[]}\n--- exit 0 ---\n";
    let incomplete = "{\"completeness\":{\"complete\":false,\"reasons\":[{\"kind\":\"unresolved\",\"detail\":\"1 unresolved reference named f2\"}]},\"indexState\":[]}\n--- exit 0 ---\n";
    let text_two = "x\nComplete.\nIndex: abc write 1\nIndex: def write 2\n--- exit 0 ---\n";
    let text_one = "x\nComplete.\nIndex: fff write 3\n--- exit 0 ---\n";
    let stale = "x\nComplete.\nStale: src/a.rs\nIndex: fff write 3\n--- exit 0 ---\n";
    let nested = "{\"value\":{\"indexState\":\"keep\"},\"indexState\":[{\"folder\":\"/wt\"}]}\n--- exit 0 ---\n";
    let nested_only = "{\"value\":{\"indexState\":\"keep\"}}\n--- exit 0 ---\n";
    let stderr = "x\nIndex: abc write 1\n--- stderr ---\nIndex: def write 2\nResults truncated at 10; pass --limit to widen.\n--- exit 0 ---\n";
    let stderr_expected = "x\n--- stderr ---\nResults truncated at 10; pass --limit to widen.\n--- exit 0 ---\n";
    let lineage = r#"{"fileCount":4,"lineage":[{"branch":"zone/z","parent":null}]}"#;
    let flat = r#"{"fileCount":4,"lineage":[]}"#;
    let mut failed = Vec::new();
    for (case, is_status, layered, left, right, equal) in [
        ("JSON layers", false, false, one, two, true),
        ("completeness", false, false, complete, incomplete, false),
        ("text layers", false, false, text_two, text_one, true),
        ("stale", false, false, text_one, stale, false),
        ("nested key", false, false, nested, nested_only, true),
        ("stderr and exit", false, false, stderr, stderr_expected, true),
        ("status metadata", true, false, "{\"fileCount\":4,\"indexPath\":\"/a\",\"lastIndexed\":\"a\",\"dbSizeBytes\":1,\"walSizeBytes\":2}\n--- exit 0 ---\n", "{\"fileCount\":4,\"indexPath\":\"/b\",\"lastIndexed\":\"b\",\"dbSizeBytes\":3,\"walSizeBytes\":4}\n--- exit 0 ---\n", true),
        ("file count", true, false, "{\"fileCount\":4}", "{\"fileCount\":5}", false),
        ("nested index path", true, false, "{\"index\":{\"indexPath\":\"/a\"},\"indexPath\":\"/x\"}", "{\"index\":{\"indexPath\":\"/b\"},\"indexPath\":\"/x\"}", false),
        ("non-status size", false, false, r#"{"dbSizeBytes":1}"#, r#"{"dbSizeBytes":2}"#, false),
        ("layer build", true, false, r#"{"layerBuild":{"state":"built"}}"#, "{}", true),
        ("layer build, not a status answer", false, false, r#"{"layerBuild":{"state":"built"}}"#, "{}", false),
        ("key order kept", true, false, r#"{"layerBuild":{},"a":1,"b":2}"#, r#"{"a":1,"b":2,"indexState":[]}"#, true),
        ("lineage, layered status", true, true, lineage, flat, true),
        ("lineage, flat status", true, false, lineage, flat, false),
        ("lineage, layered non-status", false, true, lineage, flat, false),
        ("nested lineage kept", true, true, r#"{"index":{"lineage":1}}"#, r#"{"index":{"lineage":2}}"#, false),
        (
            "not read in time, index key",
            true,
            false,
            r#"{"index":{"reindexRecommended":true,"state":"complete"}}"#,
            r#"{"index":{"state":"complete"},"notReadInTime":["reindexRecommended"]}"#,
            true,
        ),
        (
            "not read in time, top-level key",
            true,
            false,
            r#"{"pendingChanges":{"added":1,"modified":0,"removed":0}}"#,
            r#"{"notReadInTime":["pendingChanges"]}"#,
            true,
        ),
        (
            "reindex recommended without a marker",
            true,
            false,
            r#"{"index":{"reindexRecommended":true}}"#,
            r#"{"index":{"reindexRecommended":false}}"#,
            false,
        ),
        (
            "unlisted key still compared",
            true,
            false,
            r#"{"index":{"reindexRecommended":true,"pendingRefs":1}}"#,
            r#"{"index":{"pendingRefs":2},"notReadInTime":["reindexRecommended"]}"#,
            false,
        ),
    ] {
        if std::panic::catch_unwind(|| {
            let stripped = strip_index_state(left, right, is_status, layered);
            assert_eq!(stripped == strip_index_state(right, left, is_status, layered), equal, "{case}");
            if case == "lineage, layered status" { assert!(!stripped.contains("lineage")); }
            if case == "JSON layers" { assert!(!stripped.contains("indexState")); }
            if case == "nested key" { assert!(stripped.contains("indexState")); }
            if case == "stderr and exit" { assert!(stripped.ends_with("--- stderr ---\nResults truncated at 10; pass --limit to widen.\n--- exit 0 ---\n")); }
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
