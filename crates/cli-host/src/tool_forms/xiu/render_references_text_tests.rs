// codechi:test zut
use super::render_references_text::render_references_text;
use serde_json::json;

#[test]
fn zut_render_references_text() {
    let rows = [
        (
            json!({"id": "src/a.rs::double",
                   "places": [
                       {"file": "src/a.rs", "line": 1, "col": 8, "end_col": 14, "kind": "definition", "verified": true},
                       {"file": "src/lib.rs", "line": 4, "col": 26, "end_col": 32, "kind": "use", "verified": false}
                   ],
                   "files": [{"file": "src/a.rs", "hash": "h1"}, {"file": "src/b.rs", "hash": "h2", "stale": true}],
                   "completeness": {"complete": false, "reasons": [{"kind": "stale", "detail": "1 stale file"}]},
                   "indexState": [{"folder": "/r", "revision": "r1", "writes": 2}]}),
            "src/a.rs::double\n  src/a.rs:1:8-14  definition\n  src/lib.rs:4:26-32  use  unverified\n\
Files:\n  src/a.rs  hash h1\n  src/b.rs  hash h2\n\
May be missing edges: 1 stale file\nStale: src/b.rs\nIndex: r1 write 2\n",
        ),
        (
            json!({"id": "src/a.rs::lonely", "places": [], "files": [{"file": "src/a.rs", "hash": null}],
                   "completeness": {"complete": true, "reasons": []}}),
            "src/a.rs::lonely\nNo places found in the index\nFiles:\n  src/a.rs  hash none\nComplete.\n",
        ),
        (
            json!({"candidates": [], "not_found": "No symbol named \"zz\" in the index.",
                   "indexState": [{"folder": "/r", "revision": "r3", "writes": 1}]}),
            "No symbol named \"zz\" in the index.\nIndex: r3 write 1\n",
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(render_references_text(&answer), want, "{answer}");
    }
}
