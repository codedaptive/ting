// codechi:test rit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    assert_eq!(
        render_diagnostic_files(&[]),
        ["  (no file source in the final output)"]
    );
}

#[test]
fn nav_rework_file_columns_and_dedup_spans_match_fork_text() {
    let file = serde_json::json!({"rank":1,"emittedChars":1234,"finalChars":1000,
        "allocatedShare":0.0125,"share":0.0125,"allowance":1234,"score":1.25,
        "graphScore":0.015625,"termHits":2,"penalty":1.125,"render":"clusters",
        "clipped":false,"path":"large.rs","kinds":"function:2","dedupSavedChars":1234,
        "dedupCovered":[[1000,1500],[2000,2000]],"spendable":null,"funded":null});
    let text = render_diagnostic_files(&[file]).join("\n");
    assert!(text.contains("  1.3%    1.3%"), "{text}");
    assert!(text.contains("  1.3  0.01563"), "{text}");
    assert!(text.contains("1.13"), "{text}");
    assert!(
        text.contains("1,234 chars already sent this session · L1000-1500,2000"),
        "{text}"
    );
}
