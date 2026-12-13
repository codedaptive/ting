use crate::done::overlay::strip_index_state;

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
    let mut failed = Vec::new();
    for (case, left, right, equal) in [
        ("JSON layers", one, two, true),
        ("completeness", complete, incomplete, false),
        ("text layers", text_two, text_one, true),
        ("stale", text_one, stale, false),
        ("nested key", nested, nested_only, true),
        ("stderr and exit", stderr, stderr_expected, true),
    ] {
        if std::panic::catch_unwind(|| {
            assert_eq!(strip_index_state(left) == strip_index_state(right), equal, "{case}");
            if case == "JSON layers" { assert!(!strip_index_state(left).contains("indexState")); }
            if case == "nested key" { assert!(strip_index_state(left).contains("indexState")); }
            if case == "stderr and exit" { assert!(strip_index_state(left).ends_with("--- stderr ---\nResults truncated at 10; pass --limit to widen.\n--- exit 0 ---\n")); }
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

case_table! {
    zut_strip_index_state,
}
