use super::*;

#[test]
fn cleanup_an_unproven_scenario_stop_fails_the_run_and_keeps_the_scenario_repo() {
    let root = TestDir::new("cleanup-run-stop");
    let commit = build_sandbox(&root.path, &["sync-after-edits"]);
    let mut env = base_env(&root.path, &commit);
    set_var(&mut env, "FAKE_STOP_FAIL", "1");
    let out = harness(&root.path, &["tessera"], &env);
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although a stop was unproven"
    );
    let scen_repo = root
        .path
        .join("work/runs/tessera/scen/sync-after-edits/repo");
    assert!(
        scen_repo.exists(),
        "the parent removed the scenario's retained repo"
    );
}

#[test]
fn cleanup_a_failing_scenario_fails_the_run() {
    let root = TestDir::new("cleanup-run-child");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    fs::write(
        root.path.join("crates/tessera-parity/tests/parity/scenarios/zz-exits-3.sh"),
        "#!/bin/sh\necho 'zz: a scenario that fails on purpose'\nexit 3\n",
    )
    .unwrap();
    let out = harness(&root.path, &["tessera"], &env);
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although a scenario exited 3"
    );
}

#[test]
fn cleanup_a_marked_run_folder_that_was_not_made_by_this_run_is_left_alone() {
    let root = TestDir::new("cleanup-run-marked");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    let run = root.path.join("work/runs/tessera");
    fs::create_dir_all(&run).unwrap();
    fs::write(run.join(".parity-run"), "").unwrap();
    fs::write(run.join("keep.txt"), "a previous run's answer\n").unwrap();
    harness(&root.path, &["tessera", "--only-queries"], &env);
    assert!(
        run.join("keep.txt").exists(),
        "a marked folder that was not this run's was removed"
    );
}

#[test]
fn cleanup_a_run_folder_that_is_a_link_is_left_as_it_is() {
    let root = TestDir::new("cleanup-run-link");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    let outside = root.path.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join(".parity-run"), "").unwrap();
    fs::write(outside.join("keep.txt"), "outside the run\n").unwrap();
    let run = root.path.join("work/runs/tessera");
    fs::create_dir_all(root.path.join("work/runs")).unwrap();
    symlink(&outside, &run).unwrap();
    harness(&root.path, &["tessera", "--only-queries"], &env);
    let is_link = fs::symlink_metadata(&run)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    assert!(is_link, "the run folder's link was removed");
    assert_eq!(
        fs::read_to_string(outside.join("keep.txt")).unwrap(),
        "outside the run\n"
    );
}
