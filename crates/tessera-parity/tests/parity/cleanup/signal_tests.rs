//! SIGTERM sent to the scenario's process group interrupts its waiting tool too. The scenario still runs cleanup:
//! it calls the fake adapter's stop and removes its repo; the interrupted tool process exits.
use std::fs;
use std::path::Path;
use std::process::Stdio;

use crate::test_dir::TestDir;

use super::{
    base_env, build_sandbox, clean_command, fake_log, guard_audit, guard_spawn, guard_output, set_var,
    term_group, wait_until, GuardEvent, Reaper,
};

/// The pid a fake tool wrote, once it has written a whole one.
fn pid_in(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

#[test]
fn cleanup_a_scenario_stopped_by_sigterm_removes_its_repo_and_stops_the_tool() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("cleanup-sigterm");
    let commit = build_sandbox(&root.path, &["sync-after-edits"]);
    let mut env = base_env(&root.path, &commit);
    set_var(&mut env, "FAKE_HANG_VERB", "index");
    let dir = root.path.join("scen/sync-after-edits");
    let script = root.path.join("crates/tessera-parity/tests/parity/scenarios/sync-after-edits.sh");
    let audit = guard_audit(&root.path);
    let child = guard_spawn(
        &root.path,
        clean_command("sh", &env)
            .arg(&script)
            .arg("fork")
            .arg(&dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("the scenario starts with creation ownership");
    let reaped = Reaper {
        root: root.path.clone(),
    };
    let hold = root.path.join("hold.pid");
    assert!(
        wait_until(60, || pid_in(&hold).is_some()),
        "the scenario never reached its tool call"
    );
    // Collect the registered child and prove the entire group absent. Polling the
    // numeric PIDs with ps could mistake reuse for a surviving tool.
    term_group(&root.path, child);
    let output = guard_output(&root.path, child).expect("scenario and its waiting tool exited");
    assert_eq!(output.status.code(), Some(143), "scenario did not run its TERM trap");
    assert!(
        !dir.join("repo").exists(),
        "the scenario's repo survived its SIGTERM"
    );
    assert!(
        fake_log(&root.path).lines().any(|l| l == "stop"),
        "the tool was not stopped after SIGTERM"
    );
    drop(reaped);
    drop(root);
    let events = audit.lock().unwrap();
    let group = events
        .iter()
        .position(|e| *e == GuardEvent::GroupExited(child));
    let removed = events
        .iter()
        .position(|e| matches!(e, GuardEvent::Deleted(_)));
    assert!(
        group.is_some_and(|at| removed.is_some_and(|gone| at < gone)),
        "{events:?}"
    );
}
