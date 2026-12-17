// codechi:test zut
use super::render_orphaned_by_text::render_orphaned_by_text;
use serde_json::json;

#[test]
fn zut_render_orphaned_by_text() {
    let rows = [
        (
            json!({"ids": ["src/lib.rs::owner", "src/lib.rs::other"],
                   "orphaned": [{"id": "src/lib.rs::helper", "name": "helper", "kind": "function", "file": "src/lib.rs",
                                 "start_line": 6, "end_line": 8}],
                   "files": [{"file": "src/lib.rs", "hash": "h1", "stale": true}],
                   "completeness": {"complete": false, "reasons": [{"kind": "stale", "detail": "1 stale file"}]},
                   "indexState": [{"folder": "/r", "revision": "r1", "writes": 2}]}),
            "Set:\n  src/lib.rs::owner\n  src/lib.rs::other\nOrphaned:\n  src/lib.rs:6-8  function helper  src/lib.rs::helper\n\
Files:\n  src/lib.rs  hash h1\nMay be missing edges: 1 stale file\nStale: src/lib.rs\nIndex: r1 write 2\n",
        ),
        (
            json!({"ids": ["src/lib.rs::caller"], "orphaned": [], "files": [{"file": "src/lib.rs", "hash": "h1"}],
                   "completeness": {"complete": true, "reasons": []}}),
            "Set:\n  src/lib.rs::caller\nNo orphaned symbols found in the index\nFiles:\n  src/lib.rs  hash h1\nComplete.\n",
        ),
        (
            json!({"candidates": [], "not_found": "No symbol named \"gone\" in the index."}),
            "No symbol named \"gone\" in the index.\n",
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(render_orphaned_by_text(&answer), want, "{answer}");
    }
}
