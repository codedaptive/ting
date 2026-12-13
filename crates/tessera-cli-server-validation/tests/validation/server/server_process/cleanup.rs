use super::*;

#[test]
fn validation_a_server_that_lost_its_state_dir_exits_on_sigterm() {
    let _slot = process_slot(true);
    let f = Fixture::new("lost-state");
    let mut launcher = Launcher::start(&f, &[]);
    assert_eq!(launcher.request(1, "ping", json!({}))["result"], json!({}));
    let lock = f.wait_for_lock();
    let pid = lock["pid"].as_i64().unwrap();
    let socket = PathBuf::from(lock["socketPath"].as_str().unwrap());
    // The server writes into the state dir until it listens; removing the dir earlier races those writes.
    f.wait_until_listening();
    assert_eq!(launcher.finish(), 0);
    std::fs::remove_dir_all(f.state()).unwrap();
    // Long temporary paths use a fallback socket outside the state dir; simulate its loss too.
    if socket.exists() {
        std::fs::remove_file(socket).unwrap();
    }
    // SAFETY: this pid belongs to the server started by this test.
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    let exited = wait_until(|| (!alive(pid)).then_some(()));
    if exited.is_none() {
        // SAFETY: this pid belongs to the server started by this test.
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    }
    assert!(exited.is_some(), "the server exits after its state dir is removed");
}

pub(super) fn validation_a_test_that_panics_after_its_server_started_leaves_no_process() {
    let _slot = process_slot(true);
    let mut server_pid = None;
    let mut launcher_pid = None;
    let mut state = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let f = Fixture::new("panic-started");
        state = Some(f.state());
        let mut launcher = Launcher::start(&f, &[]);
        launcher_pid = Some(i64::from(launcher.child.borrow().id()));
        assert_eq!(launcher.request(1, "ping", json!({}))["result"], json!({}));
        server_pid = Some(f.wait_for_lock()["pid"].as_i64().unwrap());
        panic!("simulate a failing test");
    }));
    assert!(result.is_err());
    let server_pid = server_pid.unwrap();
    let launcher_pid = launcher_pid.unwrap();
    let server_alive = alive(server_pid);
    let launcher_alive = alive(launcher_pid);
    for (pid, is_alive) in [(server_pid, server_alive), (launcher_pid, launcher_alive)] {
        if is_alive {
            // SAFETY: both pids belong to processes started by this test.
            unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
        }
    }
    assert!(!launcher_alive, "launcher was not killed and reaped");
    assert!(!server_alive, "server was not stopped");
    assert!(
        !state.unwrap().exists(),
        "fixture repository was not removed"
    );
}
