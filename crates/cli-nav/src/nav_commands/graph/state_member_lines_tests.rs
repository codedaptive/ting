// codechi:test rit
//! The end lines read back from an answer's JSON state members: the completeness line (only when
//! the answer has a `completeness` member), the `Stale:` lines and the `Index:` lines of
//! SPEC-ting-server rules 45 and 53, the same lines the MCP text answer ends with.

use super::state_member_lines;
use ::shared::{Edge, Node};
use ::tool_nav::handlers::impact::handle_impact;
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Map, Value};

#[test]
fn zut_state_member_lines() {
    let layer = |revision: Value, writes: u64| json!({"folder": "/repo", "revision": revision, "writes": writes});
    let rows = [
        (
            "complete, one layer",
            json!({"completeness": {"complete": true, "reasons": []}, "indexState": [layer(json!("abc"), 3)]}),
            "Complete.\nIndex: abc write 3\n",
        ),
        (
            "reasons in their order, stale files, two layers, a null revision",
            json!({
                "completeness": {"complete": false, "reasons": [
                    {"kind": "unresolved", "detail": "2 unresolved references named t"},
                    {"kind": "stale", "detail": "1 file differs on disk from the index: a.ts"},
                    {"kind": "incomplete-index", "detail": "the index's last build or sync did not finish, and a sync is finishing it"},
                ]},
                "indexState": [layer(Value::Null, 0), layer(json!("base"), 7)],
                "staleFiles": ["a.ts", "b.ts"],
            }),
            "May be missing edges: 2 unresolved references named t; 1 file differs on disk from the index: a.ts; \
             the index's last build or sync did not finish, and a sync is finishing it\nStale: a.ts\nStale: b.ts\nIndex: no revision write 0\n\
             Index: base write 7\n",
        ),
        (
            "every other kind is read back",
            json!({
                "completeness": {"complete": false, "reasons": [
                    {"kind": "name-only", "detail": "1 edge bound by name only"},
                    {"kind": "dynamic", "detail": "dynamic dispatch can reach t"},
                    {"kind": "not-indexed", "detail": "4 files failed to parse"},
                    {"kind": "cut-short", "detail": "cut short by depth 2"},
                ]},
                "indexState": [layer(json!("abc"), 1)],
            }),
            "May be missing edges: 1 edge bound by name only; dynamic dispatch can reach t; 4 files failed to parse; \
             cut short by depth 2\nIndex: abc write 1\n",
        ),
        (
            "a not-run reason is read back, not dropped as complete",
            json!({
                "completeness": {"complete": false, "reasons": [{"kind": "not-run", "detail": "the query did not run"}]},
                "indexState": [layer(json!("abc"), 1)],
            }),
            "May be missing edges: the query did not run\nIndex: abc write 1\n",
        ),
        (
            "no completeness member, as callees: no completeness line",
            json!({"indexState": [layer(json!("abc"), 2)], "staleFiles": ["a.ts"]}),
            "Stale: a.ts\nIndex: abc write 2\n",
        ),
        (
            "no completeness member, nothing stale",
            json!({"indexState": [layer(Value::Null, 0)]}),
            "Index: no revision write 0\n",
        ),
    ];
    for (case, value, expected) in rows {
        assert_eq!(state_member_lines(&value), expected, "{case}");
    }
}

mod integration {
    use super::*;

    /// `parseToken` (lex.ts) called by `caller` (main.ts).
    fn project() -> TestProject {
        let node = |id: &str, name: &str, path: &str| -> Node {
            serde_json::from_value(json!({
                "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
                "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
            }))
            .unwrap()
        };
        let edge: Edge = serde_json::from_value(json!({"source": "c", "target": "p", "kind": "calls"})).unwrap();
        TestProject::with_rows("nav-impact-state", &[node("p", "parseToken", "lex.ts"), node("c", "caller", "main.ts")], &[edge], &[], true)
    }

    #[test]
    fn zit_state_member_lines_end_the_tools_text_answer() {
        let p = project();
        let project = p.open();
        for symbol in ["parseToken", "zzzq"] {
            let args = |format: Option<&str>| -> Map<String, Value> {
                let mut args = Map::new();
                args.insert("symbol".into(), json!(symbol));
                if let Some(format) = format {
                    args.insert("format".into(), json!(format));
                }
                args
            };
            let value: Value = serde_json::from_str(&handle_impact(&project, &args(Some("json")), None).content[0].text).unwrap();
            let text = handle_impact(&project, &args(None), None).content[0].text.clone();
            let lines = state_member_lines(&value);
            // The MCP text puts a blank line before its end and no newline after the last line.
            assert!(format!("{text}\n").ends_with(&format!("\n\n{lines}")), "{symbol}: {text:?} does not end with {lines:?}");
        }
        project.close().unwrap();
    }
}
