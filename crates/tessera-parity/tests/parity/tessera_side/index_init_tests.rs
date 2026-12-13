//! `index <dir>` runs init alone with the ready timeout and returns its result.
use super::{fake_calls, mcp_result, run_adapter, side_dir, side_env, side_path, AdapterRun};
use crate::test_dir::TestDir;

fn index(dir: &TestDir, timeout_s: &str) -> AdapterRun {
    let mut env = side_env(&dir.path);
    env.push(("PARITY_READY_TIMEOUT_S".to_string(), timeout_s.to_string()));
    run_adapter(&dir.path, &["index", &side_path(&dir.path, "repo")], &env)
}

fn assert_init_and_count_following_calls(dir: &TestDir) -> usize {
    let calls = fake_calls(&dir.path);
    assert!(!calls.is_empty(), "init was not called");
    assert_eq!(calls[0].args, ["init", "-y", "."]);
    assert_eq!(calls[0].cwd, side_path(&dir.path, "repo"));
    assert_eq!(calls[0].home, side_path(&dir.path, "home"));
    assert_eq!(calls[0].state, side_path(&dir.path, "state"));
    calls.len() - 1
}

fn index_runs_init_alone_and_returns_its_output() {
    let dir = side_dir("index-init-alone");
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/reply", &mcp_result("**Ting Status**\n\nFiles: 3", false));
    let run = index(&dir, "30");
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.stdout, "init complete\n");
    assert_eq!(assert_init_and_count_following_calls(&dir), 0);
}

fn index_propagates_init_failure_without_polling() {
    let dir = side_dir("index-init-fail");
    dir.write("fake/reply.1", "init failed\n");
    dir.write("fake/code.1", "17");
    let run = index(&dir, "60");
    assert_eq!(run.code, 17, "{run:?}");
    assert_eq!(run.stdout, "init failed\n");
    assert_eq!(run.stderr, "");
    assert_eq!(assert_init_and_count_following_calls(&dir), 0);
}

fn index_init_uses_ready_timeout_not_call_timeout() {
    let dir = side_dir("index-init-bound");
    dir.write("fake/reply.1", "init complete\n");
    dir.write("fake/delay.1", "3");
    let mut env = side_env(&dir.path);
    env.push(("PARITY_CALL_TIMEOUT_S".into(), "2".into()));
    env.push(("PARITY_READY_TIMEOUT_S".into(), "60".into()));
    let run = run_adapter(&dir.path, &["index", &side_path(&dir.path, "repo")], &env);
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.stdout, "init complete\n");
    assert_eq!(assert_init_and_count_following_calls(&dir), 0);
}

case_table! {
    index_runs_init_alone_and_returns_its_output,
    index_propagates_init_failure_without_polling,
    index_init_uses_ready_timeout_not_call_timeout,
}
