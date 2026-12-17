// codechi:test zit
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

#[test]
fn result_text_is_printed_with_one_final_newline() {
    let bare = query_with(&mcp_result("first\nsecond", false), 0);
    assert_eq!((bare.code, bare.stdout.as_str()), (0, "first\nsecond\n"), "{bare:?}");
    let ended = query_with(&mcp_result("first\nsecond\n", false), 0);
    assert_eq!((ended.code, ended.stdout.as_str()), (0, "first\nsecond\n"), "{ended:?}");
}

#[test]
fn is_error_result_prints_its_text_and_exits_1() {
    let run = query_with(&mcp_result("Symbol not found: CodexMemoryStore", true), 2);
    assert_eq!(run.code, 1, "{run:?}");
    assert_eq!(run.stdout, "Symbol not found: CodexMemoryStore\n");
}

#[test]
fn botlink_failure_exits_2_with_a_reason() {
    let run = query_with(r#"{"ok":false,"error":"x"}"#, 1);
    assert_eq!(run.code, 2, "{run:?}");
    assert!(!run.stderr.trim().is_empty(), "stderr names the failure: {run:?}");
}

#[test]
fn botlink_usage_error_exits_2_with_a_reason() {
    let run = query_with("", 64);
    assert_eq!(run.code, 2, "{run:?}");
    assert!(!run.stderr.trim().is_empty(), "stderr names the failure: {run:?}");
}

#[test]
fn non_json_answer_exits_2_with_a_reason() {
    let run = query_with("not json at all", 0);
    assert_eq!(run.code, 2, "{run:?}");
    assert!(!run.stderr.trim().is_empty(), "stderr names the failure: {run:?}");
}
