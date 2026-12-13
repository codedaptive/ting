//! Tool logs kept before a run's disposable state is removed. The sandbox wrapper writes the fork's log layout
//! (builder.log and server.log directly under the state folder) at index time, before an index failure, and logs what
//! it finds at each path when the stop runs, before any cleanup. A run keeps its logs in <run>/tool-logs/, archived
//! after a confirmed stop and before the state, home and repo go. An adversarial source, destination or existing
//! artifact fails the run and keeps every source, repo and home; nothing is followed through a link, adopted, or
//! written over an existing file.
use std::fs;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;

use crate::cleanup::{fake_log, run_sh, set_var, ShRun};
use crate::test_dir::TestDir;

use super::logs_env::logs_env;
use super::logs_sandbox::logs_sandbox;

const BUILDER: &str = "builder log: cold build\n";
const SERVER: &str = "server log: serving\n";
const VICTIM: &str = "victim\n";

fn logs_run(root: &Path, env: &[(String, String)]) -> ShRun {
    run_sh(
        &root.join("crates/tessera-parity/tests/parity/bin/run-harness.sh"),
        &["tessera", "--only-queries"],
        env,
    )
}

fn logs_text(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| format!("<unreadable {}: {error}>", path.display()))
}

fn logs_is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Each (path below the run, kind) pair must have been observed by the stop, before any cleanup.
fn logs_assert_at_stop(root: &Path, expected: &[(&str, &str)]) {
    let log = fake_log(root);
    for (rel, kind) in expected {
        assert!(
            log.lines().any(|l| l == format!("observed {rel} {kind}")),
            "at the stop, {rel} was not a {kind}: {log}"
        );
    }
}

fn logs_assert_kept(run: &Path) {
    for kept in ["state", "repo", "home"] {
        assert!(
            run.join(kept).exists(),
            "{} was removed although a tool log could not be archived",
            run.join(kept).display()
        );
    }
}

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

fn cleanup_a_linked_artifact_folder_is_not_written_through() {
    let root = TestDir::new("logs-dest");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let outside = root.path.join("outside");
    let env = logs_env(&root.path, &commit, "dest-link");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[("tool-logs", "link"), ("state/builder.log", "file")],
    );
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although the artifact folder was a link"
    );
    assert!(
        logs_is_link(&run.join("tool-logs")),
        "the artifact folder's link was replaced"
    );
    for name in ["builder.log", "server.log"] {
        assert!(
            !outside.join(name).exists(),
            "{name} was written through the link into {}",
            outside.display()
        );
    }
    assert_eq!(
        logs_text(&run.join("state/builder.log")),
        BUILDER,
        "the state's builder.log was changed"
    );
    logs_assert_kept(&run);
}

fn cleanup_an_existing_artifact_is_not_overwritten() {
    let root = TestDir::new("logs-exists");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let env = logs_env(&root.path, &commit, "dest-exists");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[("tool-logs", "folder"), ("tool-logs/builder.log", "file")],
    );
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although an artifact already existed"
    );
    assert_eq!(
        logs_text(&run.join("tool-logs/builder.log")),
        "prior\n",
        "the prior artifact was overwritten"
    );
    assert_eq!(
        logs_text(&run.join("state/builder.log")),
        BUILDER,
        "the state's builder.log was removed with the collision"
    );
    logs_assert_kept(&run);
}

fn cleanup_an_unowned_artifact_folder_is_not_adopted() {
    let root = TestDir::new("logs-foreign");
    let commit = logs_sandbox(&root.path);
    let run = root.path.join("work/runs/tessera");
    let env = logs_env(&root.path, &commit, "dest-foreign");
    let out = logs_run(&root.path, &env);
    logs_assert_at_stop(
        &root.path,
        &[("tool-logs", "folder"), ("tool-logs/notes.txt", "file")],
    );
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although the artifact folder held another run's notes"
    );
    assert_eq!(
        logs_text(&run.join("tool-logs/notes.txt")),
        "a previous run notes\n",
        "the foreign notes were changed"
    );
    assert!(
        !run.join("tool-logs/builder.log").exists(),
        "a log was archived into a folder the run did not make"
    );
    logs_assert_kept(&run);
}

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

// slow: two complete harness runs distinguish a second-copy I/O failure from failed final archive proof.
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

case_table! {
    cleanup_a_successful_run_archives_its_tool_logs_before_it_removes_the_state,
    cleanup_an_index_failure_archives_its_tool_logs_after_a_confirmed_stop,
    cleanup_a_tool_log_that_is_a_link_fails_the_run_and_archives_nothing_through_it,
    cleanup_a_hard_linked_tool_log_fails_the_run_and_archives_nothing_through_it,
    cleanup_a_tool_log_that_is_a_folder_fails_the_run_and_keeps_it,
    cleanup_a_linked_artifact_folder_is_not_written_through,
    cleanup_an_existing_artifact_is_not_overwritten,
    cleanup_an_unowned_artifact_folder_is_not_adopted,
    cleanup_a_failure_after_one_archive_keeps_every_source_and_the_repo,
    cleanup_an_unproven_stop_keeps_the_tool_logs_and_archives_nothing,
    cleanup_an_empty_or_non_directory_archive_entry_is_not_adopted,
    cleanup_a_fifo_tool_log_is_rejected_without_opening_it,
    cleanup_archive_boundaries_are_rechecked_after_the_stop,
    cleanup_a_copy_or_final_proof_failure_keeps_every_source_and_resource,
    cleanup_other_tool_logs_are_archived_with_their_original_basenames,
}
