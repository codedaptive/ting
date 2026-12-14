use super::*;

#[test]
fn cleanup_a_successful_run_archives_its_tool_logs_before_it_removes_the_state() {
    let root = TestDir::new("logs-ok");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let env = logs_env(&root.path, &commit, "");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[
            ("state/builder.log", "file"),
            ("state/server.log", "file"),
            ("tool-logs", "absent"),
        ],
    );
    assert_eq!(out.code, 0, "run-harness failed: {}", out.stderr);
    assert_eq!(
        logs_text(&run.join("tool-logs/builder.log")),
        BUILDER,
        "the archived builder.log is not the state's"
    );
    assert_eq!(
        logs_text(&run.join("tool-logs/server.log")),
        SERVER,
        "the archived server.log is not the state's"
    );
    for gone in ["state", "repo", "home"] {
        assert!(
            !run.join(gone).exists(),
            "{} survived the run",
            run.join(gone).display()
        );
    }
}

#[test]
fn cleanup_an_index_failure_archives_its_tool_logs_after_a_confirmed_stop() {
    let root = TestDir::new("logs-index");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let mut env = logs_env(&root.path, &commit, "");
    set_var(&mut env, "FAKE_INDEX_FAIL", "1");
    let out = logs_run(&root.path, &env);
    assert!(
        out.stderr.contains("run-harness: index failed"),
        "the index did not fail: {}",
        out.stderr
    );
    logs_assert_at_stop(
        &root.path,
        &[
            ("state/builder.log", "file"),
            ("state/server.log", "file"),
            ("tool-logs", "absent"),
        ],
    );
    assert_ne!(out.code, 0, "run-harness exited 0 after its index failed");
    assert!(
        fake_log(&root.path).lines().any(|l| l == "stop"),
        "the tool was not stopped after the index failed"
    );
    assert_eq!(
        logs_text(&run.join("tool-logs/builder.log")),
        BUILDER,
        "the archived builder.log is not the state's"
    );
    assert_eq!(
        logs_text(&run.join("tool-logs/server.log")),
        SERVER,
        "the archived server.log is not the state's"
    );
    for gone in ["state", "repo", "home"] {
        assert!(
            !run.join(gone).exists(),
            "{} survived the failed index",
            run.join(gone).display()
        );
    }
}
