//! Unserved queries skip without a Tessera call; orphans reaches botlink, and empty jobs and open-dbs use state only.
use super::{fake_calls, last_line, query_row, run_adapter, side_dir, side_env, side_path};

fn zit_unserved_tool_row_skips_without_a_call() {
    let dir = side_dir("skip-unserved");
    let repo = side_path(&dir.path, "repo");
    let run = run_adapter(&dir.path, &["query", &repo, "bogus", "token"], &side_env(&dir.path));
    assert_eq!(run.code, 4, "{run:?}");
    assert_eq!(run.stdout, "");
    assert_eq!(last_line(&run.stderr), "tessera: skipped: not served: bogus");
    assert!(fake_calls(&dir.path).is_empty(), "Tessera was called");
}

fn zit_orphans_base_is_served_with_a_botlink_call() {
    let dir = side_dir("served-orphans");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply", &super::mcp_result("an answer", false));
    let row = query_row("orphans", "base");
    let mut args = vec!["query", repo.as_str(), "orphans"];
    args.extend(row.iter().map(String::as_str));
    let run = run_adapter(&dir.path, &args, &side_env(&dir.path));
    assert_eq!(run.code, 0, "orphans/base: {run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "orphans/base: {calls:?}");
    assert_eq!(super::botlink_json(&calls[0], "orphans"), serde_json::json!({
        "projectPath": repo, "base": "df3fc8295"
    }));
}

/// With no builder.log and no server.pid in the state dir, `jobs` and `open-dbs` answer empty with exit 0, read
/// from the state dir alone: no Tessera process is started.
fn jobs_and_open_dbs_answer_empty_without_a_call() {
    let dir = side_dir("empty-verbs");
    for verb in ["jobs", "open-dbs"] {
        let run = run_adapter(&dir.path, &[verb], &side_env(&dir.path));
        assert_eq!((run.code, run.stdout.as_str()), (0, ""), "{verb}: {run:?}");
        assert!(fake_calls(&dir.path).is_empty(), "{verb}: Tessera was called");
    }
}

case_table! {
    zit_unserved_tool_row_skips_without_a_call,
    zit_orphans_base_is_served_with_a_botlink_call,
    jobs_and_open_dbs_answer_empty_without_a_call,
}
