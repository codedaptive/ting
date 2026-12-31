// codechi:test zut
use super::render_reachable_text::render_reachable_text;
use serde_json::json;

#[test]
fn zut_render_reachable_text() {
    let rows = [
        (
            json!({"id": "src/a.rs::double", "reached": true, "from_outside": false,
                   "by": [
                       {"id": null, "file": "src/lib.rs", "line": 2, "kind": "import"},
                       {"id": "src/lib.rs::caller", "file": "src/lib.rs", "line": 4, "kind": "call"}
                   ],
                   "files": [{"file": "src/a.rs", "hash": "h1"}, {"file": "src/lib.rs", "hash": "h2", "stale": true}],
                   "completeness": {"complete": false, "reasons": [{"kind": "unresolved", "detail": "2 unresolved references"}]},
                   "indexState": [{"folder": "/r", "revision": "r1", "writes": 2}]}),
            "src/a.rs::double\nreached: true\nfrom_outside: false\n  src/lib.rs:2  import  file level\n\
\x20 src/lib.rs:4  call  src/lib.rs::caller\nFiles:\n  src/a.rs  hash h1\n  src/lib.rs  hash h2\n\
May be missing edges: 2 unresolved references\nStale: src/lib.rs\nIndex: r1 write 2\n",
        ),
        (
            json!({"id": "src/a.rs::main", "reached": false, "from_outside": true, "by": [],
                   "files": [{"file": "src/a.rs", "hash": "h1"}]}),
            "src/a.rs::main\nreached: false\nfrom_outside: true\nNo uses found in the index\nFiles:\n  src/a.rs  hash h1\n",
        ),
        (
            json!({"candidates": [{"id": "a.rs::x", "kind": "function", "file": "a.rs", "start_line": 1, "end_line": 2},
                                  {"id": "b.rs::x", "kind": "function", "file": "b.rs", "stale": true}]}),
            "Several symbols match; ask again with an id:\n  a.rs::x  function  a.rs:1-2\n  b.rs::x  function\nStale: b.rs\n",
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(render_reachable_text(&answer), want, "{answer}");
    }
}
