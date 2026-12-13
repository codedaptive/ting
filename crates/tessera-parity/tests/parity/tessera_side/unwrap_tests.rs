//! Unit 1 behaviour 5, the unwrap: a result prints `content[0].text` with one final newline and exits 0; an isError
//! result prints the same and exits 1; botlink's own failure (exit 1 or 64) or a non-JSON answer exits 2 with a
//! reason on stderr (tool.sh's call codes).
use super::{mcp_result, run_adapter, side_dir, side_env, side_path, AdapterRun};

fn query_with(reply: &str, code: i32) -> AdapterRun {
    let dir = side_dir("unwrap");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply", reply);
    dir.write("fake/code", &code.to_string());
    run_adapter(
        &dir.path,
        &["query", &repo, "node", "CodexMemoryStore"],
        &side_env(&dir.path),
    )
}

fn reply_rows() {
    let rows = [
        ("bare text", (mcp_result("first\nsecond", false), 0, 0, Some("first\nsecond\n"))),
        ("final newline", (mcp_result("first\nsecond\n", false), 0, 0, Some("first\nsecond\n"))),
        ("tool error", (mcp_result("Symbol not found: CodexMemoryStore", true), 2, 1,
            Some("Symbol not found: CodexMemoryStore\n"))),
        ("botlink failure", (r#"{"ok":false,"error":"x"}"#.into(), 1, 2, None)),
        ("usage error", (String::new(), 64, 2, None)),
        ("non-JSON", ("not json at all".into(), 0, 2, None)),
    ];
    crate::cases::check(1, rows, |(reply, code, exit, stdout)| {
        let run = query_with(&reply, code);
        assert_eq!(run.code, exit, "{run:?}");
        if let Some(expected) = stdout {
            assert_eq!(run.stdout, expected);
        } else {
            assert!(!run.stderr.trim().is_empty(), "stderr names the failure: {run:?}");
        }
    });
}

case_table! { reply_rows, }
