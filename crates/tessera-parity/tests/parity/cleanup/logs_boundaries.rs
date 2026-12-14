use super::*;

#[test]
fn cleanup_a_fifo_tool_log_is_rejected_without_opening_it() {
    let root = TestDir::new("logs-fifo");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let out = logs_run(&root.path, &logs_env(&root.path, &commit, "source-fifo"));
    logs_assert_at_stop(&root.path, &[("state/server.log", "fifo")]);
    assert_ne!(out.code, 0, "fifo accepted: {}", out.stderr);
    assert!(
        out.stderr.contains("tool log archive failed"),
        "{}",
        out.stderr
    );
    assert!(fs::symlink_metadata(run.join("state/server.log"))
        .unwrap()
        .file_type()
        .is_fifo());
    assert_eq!(logs_text(&run.join("state/builder.log")), BUILDER);
    assert!(!run.join("tool-logs").exists());
    logs_assert_kept(&run);
}

// slow: three isolated harness runs replace different ownership boundaries after stop-time observation.
#[test]
fn cleanup_archive_boundaries_are_rechecked_after_the_stop() {
    for adversary in ["state-link", "ancestor-link", "root-replaced"] {
        let root = TestDir::new(adversary);
        let commit = logs_sandbox(&root.path);
        let run = root.path.join("work/runs/tessera");
        let out = logs_run(&root.path, &logs_env(&root.path, &commit, adversary));
        logs_assert_at_stop(
            &root.path,
            &[("state/builder.log", "file"), ("tool-logs", "absent")],
        );
        assert!(fake_log(&root.path).lines().any(|line| line == "stop"));
        assert_ne!(out.code, 0, "changed boundary accepted: {}", out.stderr);
        assert!(
            out.stderr.contains("parity: cleanup failed"),
            "{}",
            out.stderr
        );
        let retained = match adversary {
            "ancestor-link" => root.path.join("outside/held-runs/tessera"),
            "root-replaced" => run.with_file_name("tessera-held"),
            _ => run.clone(),
        };
        let state = if adversary == "state-link" {
            assert!(logs_is_link(&run.join("state")));
            retained.join("saved-state")
        } else {
            retained.join("state")
        };
        assert_eq!(logs_text(&state.join("builder.log")), BUILDER);
        assert_eq!(logs_text(&state.join("server.log")), SERVER);
        assert!(!retained.join("tool-logs").exists());
        logs_assert_kept(&retained);
        if adversary == "ancestor-link" {
            assert!(logs_is_link(&root.path.join("work/runs")));
        }
        if adversary == "root-replaced" {
            assert_eq!(logs_text(&run.join("foreign.txt")), "foreign run\n");
            logs_assert_kept(&run);
        }
        assert_eq!(logs_text(&root.path.join("outside/victim.log")), VICTIM);
    }
}
