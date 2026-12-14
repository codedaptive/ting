use super::*;

#[test]
fn cleanup_a_failure_after_one_archive_keeps_every_source_and_the_repo() {
    let root = TestDir::new("logs-after");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let env = logs_env(&root.path, &commit, "server-link");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[("state/builder.log", "file"), ("state/server.log", "link")],
    );
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although server.log was a link"
    );
    assert!(
        logs_is_link(&run.join("state/server.log")),
        "the linked server.log was removed"
    );
    assert_eq!(
        logs_text(&run.join("state/builder.log")),
        BUILDER,
        "the builder.log source was removed or changed"
    );
    assert_eq!(
        logs_text(&root.path.join("outside/victim.log")),
        VICTIM,
        "the link's target changed"
    );
    // The linked source fails pre-copy validation; any artifact present must still match its source.
    for (name, bytes) in [("builder.log", BUILDER), ("server.log", SERVER)] {
        let archived = run.join("tool-logs").join(name);
        if archived.exists() {
            assert_eq!(
                logs_text(&archived),
                bytes,
                "the partial archive of {name} changed"
            );
        }
    }
    logs_assert_kept(&run);
}

#[test]
fn cleanup_an_unproven_stop_keeps_the_tool_logs_and_archives_nothing() {
    let root = TestDir::new("logs-stop");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let mut env = logs_env(&root.path, &commit, "");
    set_var(&mut env, "FAKE_STOP_FAIL", "1");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[
            ("state/builder.log", "file"),
            ("state/server.log", "file"),
            ("tool-logs", "absent"),
        ],
    );
    assert!(
        out.stderr.contains("parity: stop unproven"),
        "the stop was not refused: {}",
        out.stderr
    );
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although a stop was unproven"
    );
    assert!(
        !run.join("tool-logs").exists(),
        "logs were archived although the stop was unproven"
    );
    assert_eq!(logs_text(&run.join("state/builder.log")), BUILDER);
    assert_eq!(logs_text(&run.join("state/server.log")), SERVER);
    logs_assert_kept(&run);
}

// slow: two isolated harness runs prove refusal of both an empty foreign folder and a regular-file collision.
#[test]
fn cleanup_an_empty_or_non_directory_archive_entry_is_not_adopted() {
    for adversary in ["dest-empty", "dest-file"] {
        let root = TestDir::new(adversary);
        let commit = logs_sandbox(&root.path);
        let run = root.path.join("work/runs/tessera");
        let out = logs_run(&root.path, &logs_env(&root.path, &commit, adversary));
        let kind = if adversary == "dest-empty" {
            "folder"
        } else {
            "file"
        };
        logs_assert_at_stop(&root.path, &[("tool-logs", kind)]);
        assert_ne!(out.code, 0, "unowned archive entry adopted: {}", out.stderr);
        assert!(
            out.stderr.contains("tool log archive failed"),
            "{}",
            out.stderr
        );
        if adversary == "dest-empty" {
            assert_eq!(fs::read_dir(run.join("tool-logs")).unwrap().count(), 0);
        } else {
            assert_eq!(logs_text(&run.join("tool-logs")), "prior folder entry\n");
        }
        assert_eq!(logs_text(&run.join("state/builder.log")), BUILDER);
        assert_eq!(logs_text(&run.join("state/server.log")), SERVER);
        logs_assert_kept(&run);
    }
}
