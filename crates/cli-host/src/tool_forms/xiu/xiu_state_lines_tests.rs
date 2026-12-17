// codechi:test rit
use super::xiu_state_lines::xiu_state_lines;
use serde_json::json;

#[test]
fn zut_xiu_state_lines() {
    let rows = [
        (vec![], json!({"file": "a.ts"}), ""),
        (vec!["a.ts", "b.ts"], json!({}), "Stale: a.ts\nStale: b.ts\n"),
        (vec!["a.ts", "a.ts"], json!({"staleFiles": ["a.ts", "c.ts"]}), "Stale: a.ts\nStale: c.ts\n"),
        (
            vec![],
            json!({"indexState": [
                {"folder": "/r", "revision": "abc123", "writes": 7},
                {"folder": "/r/w", "revision": null, "writes": 2},
                {"folder": "/r/x", "revision": "", "writes": 0}
            ]}),
            "Index: abc123 write 7\nIndex: no revision write 2\nIndex: no revision write 0\n",
        ),
        (
            vec!["a.ts"],
            json!({"staleFiles": ["b.ts"], "indexState": [{"folder": "/r", "revision": "r1", "writes": 3}]}),
            "Stale: a.ts\nStale: b.ts\nIndex: r1 write 3\n",
        ),
        (
            vec!["a.ts"],
            json!({"staleFiles": ["b.ts"], "folderRevision": "old", "indexState": [{"folder": "/r", "revision": "pin", "writes": 3}]}),
            "Stale: a.ts\nStale: b.ts\nFolder: old\nIndex: pin write 3\n",
        ),
        (
            vec![],
            json!({"folderRevision": null, "indexState": [{"folder": "/r", "revision": "pin", "writes": 3}]}),
            "Folder: no revision\nIndex: pin write 3\n",
        ),
        (vec![], json!({"completeness": {"complete": true, "reasons": []}}), "Complete.\n"),
        (
            vec![],
            json!({"completeness": {"complete": false, "reasons": [
                {"kind": "unresolved", "detail": "3 unresolved references named parse"},
                {"kind": "stale", "detail": "1 stale file"}
            ]}}),
            "May be missing edges: 3 unresolved references named parse; 1 stale file\n",
        ),
        (
            vec!["a.ts"],
            json!({"indexState": [{"folder": "/r", "revision": "r2", "writes": 5}],
                   "completeness": {"complete": false, "reasons": [{"kind": "stale", "detail": "1 stale file"}]}}),
            "May be missing edges: 1 stale file\nStale: a.ts\nIndex: r2 write 5\n",
        ),
    ];
    for (stale, answer, want) in rows {
        let stale: Vec<String> = stale.into_iter().map(String::from).collect();
        assert_eq!(xiu_state_lines(&stale, &answer), want, "{stale:?} {answer}");
    }
}
