use super::*;

// slow: two complete harness runs distinguish a second-copy I/O failure from failed final archive proof.
#[test]
fn cleanup_a_copy_or_final_proof_failure_keeps_every_source_and_resource() {
    for adversary in ["copy-failure", "copy-tamper"] {
        let root = TestDir::new(adversary);
        let commit = logs_sandbox(&root.path);
        let run = root.path.join("work/runs/tessera");
        let out = logs_run(&root.path, &logs_env(&root.path, &commit, adversary));
        logs_assert_at_stop(
            &root.path,
            &[
                ("state/builder.log", "file"),
                ("state/server.log", "file"),
                ("tool-logs", "absent"),
            ],
        );
        assert!(
            fake_log(&root.path)
                .lines()
                .any(|line| line == "archive-first-copy-proved"),
            "the fault did not see a completed first copy: {}",
            out.stderr
        );
        assert_ne!(out.code, 0, "partial archive accepted: {}", out.stderr);
        assert!(
            out.stderr.contains("tool log archive failed"),
            "{}",
            out.stderr
        );
        assert_eq!(logs_text(&run.join("state/builder.log")), BUILDER);
        assert_eq!(logs_text(&run.join("state/server.log")), SERVER);
        let first = if adversary == "copy-failure" {
            BUILDER
        } else {
            "tampered archive\n"
        };
        assert_eq!(logs_text(&run.join("tool-logs/builder.log")), first);
        if adversary == "copy-failure" {
            assert!(out.stderr.contains("injected second archive I/O failure"));
            assert!(!run.join("tool-logs/server.log").exists());
        } else {
            assert_eq!(logs_text(&run.join("tool-logs/server.log")), SERVER);
        }
        logs_assert_kept(&run);
    }
}

#[test]
fn cleanup_other_tool_logs_are_archived_with_their_original_basenames() {
    let root = TestDir::new("logs-extra");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let out = logs_run(&root.path, &logs_env(&root.path, &commit, "extra-log"));
    logs_assert_at_stop(
        &root.path,
        &[
            ("state/watcher.log", "file"),
            ("state/builder.log.1", "file"),
        ],
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(logs_text(&run.join("tool-logs/builder.log")), BUILDER);
    assert_eq!(logs_text(&run.join("tool-logs/server.log")), SERVER);
    assert_eq!(
        logs_text(&run.join("tool-logs/watcher.log")),
        "watcher log: synced\n"
    );
    assert_eq!(
        logs_text(&run.join("tool-logs/builder.log.1")),
        "builder log: prior build\n"
    );
    for gone in ["state", "repo", "home"] {
        assert!(!run.join(gone).exists());
    }
}
