use super::*;

#[test]
fn cleanup_a_tool_log_that_is_a_link_fails_the_run_and_archives_nothing_through_it() {
    let root = TestDir::new("logs-link");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let env = logs_env(&root.path, &commit, "source-link");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[("state/builder.log", "link"), ("state/server.log", "file")],
    );
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although a tool log was a link"
    );
    assert!(
        logs_is_link(&run.join("state/builder.log")),
        "the linked builder.log was removed"
    );
    assert_eq!(
        logs_text(&root.path.join("outside/victim.log")),
        VICTIM,
        "the link's target changed"
    );
    assert!(
        !run.join("tool-logs/builder.log").exists(),
        "a linked builder.log was archived"
    );
    logs_assert_kept(&run);
}

#[test]
fn cleanup_a_hard_linked_tool_log_fails_the_run_and_archives_nothing_through_it() {
    let root = TestDir::new("logs-hard");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let env = logs_env(&root.path, &commit, "source-hardlink");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[
            ("state/builder.log", "hardlink"),
            ("state/server.log", "file"),
        ],
    );
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although a tool log was hard-linked"
    );
    assert_eq!(
        logs_text(&root.path.join("outside/victim.log")),
        VICTIM,
        "the hard-linked target changed"
    );
    assert!(
        run.join("state/builder.log").exists(),
        "the hard-linked builder.log was removed"
    );
    assert!(
        !run.join("tool-logs/builder.log").exists(),
        "a hard-linked builder.log was archived"
    );
    logs_assert_kept(&run);
}

#[test]
fn cleanup_a_tool_log_that_is_a_folder_fails_the_run_and_keeps_it() {
    let root = TestDir::new("logs-dir");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let env = logs_env(&root.path, &commit, "source-dir");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[
            ("state/builder.log", "file"),
            ("state/server.log", "folder"),
        ],
    );
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although a tool log was a folder"
    );
    assert!(
        run.join("state/server.log").is_dir(),
        "the folder named server.log was removed"
    );
    assert!(
        !run.join("tool-logs/server.log").exists(),
        "a folder named server.log was archived"
    );
    logs_assert_kept(&run);
}
