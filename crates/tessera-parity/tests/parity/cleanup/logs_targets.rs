use super::*;

#[test]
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

#[test]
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

#[test]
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
