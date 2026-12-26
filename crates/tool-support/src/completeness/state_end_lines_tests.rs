// codechi:test zut
use super::state_end_lines;
use serde_json::json;

#[test]
fn state_end_lines_rows() {
    let rows = [
        (
            "completeness alone",
            json!({"completeness": {"complete": true, "reasons": []}}),
            "Complete.\n",
        ),
        (
            "stale files alone",
            json!({"staleFiles": ["src/a.rs", "src/b.rs"]}),
            "Stale: src/a.rs\nStale: src/b.rs\n",
        ),
        (
            "folder revision alone",
            json!({"folderRevision": "abc123"}),
            "Folder: abc123\n",
        ),
        (
            "index state alone",
            json!({"indexState": [{"folder": "/repo", "revision": "abc123", "writes": 4}]}),
            "Index: abc123 write 4\n",
        ),
        (
            "completeness absent",
            json!({"staleFiles": ["a.rs"], "folderRevision": "rev", "indexState": [{"folder": "/repo", "revision": "idx", "writes": 2}]}),
            "Stale: a.rs\nFolder: rev\nIndex: idx write 2\n",
        ),
        (
            "stale files absent",
            json!({"completeness": {"complete": true, "reasons": []}, "folderRevision": "rev", "indexState": [{"folder": "/repo", "revision": "idx", "writes": 2}]}),
            "Complete.\nFolder: rev\nIndex: idx write 2\n",
        ),
        (
            "folder revision absent",
            json!({"completeness": {"complete": true, "reasons": []}, "staleFiles": ["a.rs"], "indexState": [{"folder": "/repo", "revision": "idx", "writes": 2}]}),
            "Complete.\nStale: a.rs\nIndex: idx write 2\n",
        ),
        (
            "index state absent",
            json!({"completeness": {"complete": true, "reasons": []}, "staleFiles": ["a.rs"], "folderRevision": "rev"}),
            "Complete.\nStale: a.rs\nFolder: rev\n",
        ),
        ("null folder revision", json!({"folderRevision": null}), "Folder: no revision\n"),
        ("empty index state", json!({"indexState": []}), ""),
        ("empty stale files", json!({"staleFiles": []}), ""),
        (
            "all members in order",
            json!({
                "completeness": {"complete": false, "reasons": [
                    {"kind": "unresolved", "detail": "1 unresolved reference named run"},
                    {"kind": "not-indexed", "detail": "1 file not in the index"}
                ]},
                "staleFiles": ["a.rs", "b.rs"],
                "folderRevision": "rev",
                "indexState": [
                    {"folder": "/top", "revision": null, "writes": 3},
                    {"folder": "/base", "revision": "", "writes": 7}
                ]
            }),
            "May be missing edges: 1 unresolved reference named run; 1 file not in the index\nStale: a.rs\nStale: b.rs\nFolder: rev\nIndex: no revision write 3\nIndex: no revision write 7\n",
        ),
        (
            "name-only reason",
            json!({"completeness": {"complete": false, "reasons": [{"kind": "name-only", "detail": "3 edges bound by name only"}]}}),
            "May be missing edges: 3 edges bound by name only\n",
        ),
        (
            "dynamic reason",
            json!({"completeness": {"complete": false, "reasons": [{"kind": "dynamic", "detail": "1 dynamic call in src/d.rs"}]}}),
            "May be missing edges: 1 dynamic call in src/d.rs\n",
        ),
        (
            "cut-short reason",
            json!({"completeness": {"complete": false, "reasons": [{"kind": "cut-short", "detail": "stopped at 20 callers"}]}}),
            "May be missing edges: stopped at 20 callers\n",
        ),
        (
            "incomplete-index reason",
            json!({"completeness": {"complete": false, "reasons": [{"kind": "incomplete-index", "detail": "index still building"}]}}),
            "May be missing edges: index still building\n",
        ),
        (
            "not-run reason",
            json!({"completeness": {"complete": false, "reasons": [{"kind": "not-run", "detail": "resolver has not run"}]}}),
            "May be missing edges: resolver has not run\n",
        ),
        (
            "stale reason",
            json!({"completeness": {"complete": false, "reasons": [{"kind": "stale", "detail": "5 files changed since indexing"}]}}),
            "May be missing edges: 5 files changed since indexing\n",
        ),
        (
            "reasons sorted by kind",
            json!({"completeness": {"complete": false, "reasons": [
                {"kind": "not-run", "detail": "resolver has not run"},
                {"kind": "incomplete-index", "detail": "index still building"},
                {"kind": "cut-short", "detail": "stopped at 20 callers"},
                {"kind": "stale", "detail": "5 files changed since indexing"},
                {"kind": "not-indexed", "detail": "4 files not in the index"},
                {"kind": "dynamic", "detail": "1 dynamic call in src/d.rs"},
                {"kind": "name-only", "detail": "3 edges bound by name only"},
                {"kind": "unresolved", "detail": "2 unresolved references named go"}
            ]}}),
            "May be missing edges: 2 unresolved references named go; 3 edges bound by name only; 1 dynamic call in src/d.rs; 4 files not in the index; 5 files changed since indexing; stopped at 20 callers; index still building; resolver has not run\n",
        ),
        ("no state members", json!({}), ""),
    ];
    for (name, answer, expected) in rows {
        assert_eq!(state_end_lines(&answer), expected, "{name}");
    }
}
