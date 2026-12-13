use super::*;

#[test]
fn rit_closing_the_pipe_makes_run_builder_exit_zero_after_its_running_job() {
    // Hang guard only: stop wakes on the runner's completion, so the job does not race the production grace.
    const EXIT_GRACE_MS: &str = "600000";
    let tree = temp_tree("builder-process-close");
    let (repo, state, gate) = (tree.root.join("repo"), tree.root.join("state"), tree.root.join("release-cold-build"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let mut child = spawn_builder(&state, Some(EXIT_GRACE_MS), &[(COLD_BUILD_GATE, &gate)]);
    let watchdog = kill_after(child.0.id(), CHILD_HANG);
    let mut stdin = child.0.stdin.take().unwrap();
    let mut lines = BufReader::new(child.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|l| l.contains("\"op\":\"ready\"")), "the builder said ready");

    writeln!(stdin, "{}", serde_json::json!({ "id": 1, "op": "ensure", "projectPath": repo })).unwrap();
    let building = lines.by_ref().find(|l| l.contains("\"id\":1")).expect("ensure is answered");
    assert!(building.contains("\"kind\":\"building\""), "{building}");
    assert!(wait_until(|| builder_log(&state).iter().any(|l| l.contains(" job start cold-build "))));
    // The cold build holds the runner, so this window's steps stay queued and their waiter is still waiting when
    // the pipe closes.
    writeln!(stdin, "{}", serde_json::json!({ "id": 2, "op": "runMaintenance" })).unwrap();
    drop(stdin);
    let stopping = lines.by_ref().find(|l| l.contains("\"id\":2")).expect("runMaintenance is answered");
    assert!(stopping.contains("\"ok\":false") && stopping.contains("the index builder is stopping"), "{stopping}");
    assert!(!job_ended_ok(&state, "cold-build", &root), "the build is still held: {:?}", builder_log(&state));
    // That reply exists only once stop has set `stopping` and woken the waiters; stop then parks until the runner
    // is done (builder_service_stop.rs:33-38), which it marks only after the running job ends (run_jobs.rs:46).
    // So the build is let go while shutdown is already waiting on it.
    std::fs::write(&gate, "").unwrap();

    assert_eq!(child.0.wait().unwrap().code(), Some(0));
    drop(watchdog);
    assert!(job_ended_ok(&state, "cold-build", &root), "the running job ended before the exit: {:?}", builder_log(&state));
    assert_eq!(builder_pid_file(&state), None, "builder.pid is removed on the way out");
}

#[test]
fn rit_a_request_still_waiting_when_the_grace_runs_out_exits_zero_and_removes_builder_pid() {
    let tree = temp_tree("builder-process-grace");
    let (big, small, state) = (tree.root.join("big"), tree.root.join("small"), tree.root.join("state"));
    for n in 0..400 {
        write(&big, &format!("src/m{n}.rs"), &format!("pub fn f{n}() {{ g{n}(); }}\npub fn g{n}() {{}}\n"));
    }
    write(&small, "src/a.rs", "pub fn a() {}\n");
    index(&small);
    let mut child = spawn_builder(&state, Some("0"), &[]);
    let mut stdin = child.0.stdin.take().unwrap();
    let mut lines = BufReader::new(child.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|l| l.contains("\"op\":\"ready\"")));
    writeln!(stdin, "{}", serde_json::json!({ "id": 1, "op": "ensure", "projectPath": big })).unwrap();
    assert!(wait_until(|| builder_log(&state).iter().any(|l| l.contains(" job start cold-build "))));
    // The hold of `small` opens with a job queued behind the running cold build, so this ensure is still waiting
    // when the pipe closes and the zero grace is over.
    writeln!(stdin, "{}", serde_json::json!({ "id": 2, "op": "ensure", "projectPath": small })).unwrap();
    drop(stdin);

    assert_eq!(child.0.wait().unwrap().code(), Some(0));
    let big_root = big.to_string_lossy().into_owned();
    assert!(!job_ended_ok(&state, "cold-build", &big_root), "it exited before the job ended: {:?}", builder_log(&state));
    // The fork removes builder.pid on shutdown (main.ts:157-161).
    assert_eq!(builder_pid_file(&state), None, "builder.pid is removed on the way out");
}
