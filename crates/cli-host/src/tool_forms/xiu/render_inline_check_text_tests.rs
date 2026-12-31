// codechi:test zut
use super::render_inline_check_text::render_inline_check_text;
use serde_json::json;

#[test]
fn zut_render_inline_check_text() {
    let rows = [
        (
            json!({"id": "src/a.rs::double", "inlinable": true, "body": "x * 2",
                   "params": [{"name": "x", "text": "x: i32"}, {"name": null, "text": "(a, b): (i32, i32)"}],
                   "call_sites": [
                       {"file": "src/lib.rs", "line": 4, "col": 26, "end_col": 32, "verified": true, "side_effects": false},
                       {"file": "src/m.rs", "line": 9, "col": 5, "end_col": 11, "verified": false, "side_effects": true}
                   ],
                   "files": [{"file": "src/a.rs", "hash": "h1"}, {"file": "src/n.rs", "hash": "h2", "stale": true}],
                   "completeness": {"complete": false, "reasons": [{"kind": "stale", "detail": "1 stale file"}]},
                   "indexState": [{"folder": "/r", "revision": "r1", "writes": 2}]}),
            "src/a.rs::double\ninlinable\nbody: x * 2\nparams:\n  x  x: i32\n  (pattern)  (a, b): (i32, i32)\n\
Call sites:\n  src/lib.rs:4:26-32\n  src/m.rs:9:5-11  side effects  unverified\n\
Files:\n  src/a.rs  hash h1\n  src/n.rs  hash h2\n\
May be missing edges: 1 stale file\nStale: src/n.rs\nIndex: r1 write 2\n",
        ),
        (
            json!({"id": "src/lib.rs::bound", "inlinable": false, "reason": "defer", "call_sites": [],
                   "files": [{"file": "src/lib.rs", "hash": "h3"}], "completeness": {"complete": true, "reasons": []}}),
            "src/lib.rs::bound\nnot inlinable: defer\nNo call sites found in the index\nFiles:\n  src/lib.rs  hash h3\nComplete.\n",
        ),
        (
            json!({"id": "src/a.rs::double", "file": "src/a.rs", "hash": "h4", "stale": true,
                   "indexState": [{"folder": "/r", "revision": "r1", "writes": 2}]}),
            "src/a.rs::double\nsrc/a.rs\nhash h4\nStale: src/a.rs\nIndex: r1 write 2\n",
        ),
        (
            json!({"id": "src/a.ts::f", "unsupported": "not supported for typescript yet"}),
            "src/a.ts::f\nnot supported for typescript yet\n",
        ),
        (
            json!({"id": "src/lib.rs::Thing", "unsupported": "Thing is a struct, not a function or method."}),
            "src/lib.rs::Thing\nThing is a struct, not a function or method.\n",
        ),
        (
            json!({"unsupported": "not supported for typescript yet"}),
            "not supported for typescript yet\n",
        ),
        (
            json!({"candidates": [], "not_found": "No symbol named \"zz\" in the index."}),
            "No symbol named \"zz\" in the index.\n",
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(render_inline_check_text(&answer), want, "{answer}");
    }
}
