use super::*;

#[test]
fn validation_launchers_share_one_server_that_outlives_a_client_and_stops_on_sigterm() {
    let _slot = process_slot(true);
    let f = Fixture::new("share");
    let mut first = Launcher::start(&f, &[("CCTING_DAEMON_RETRY_MS", "0")]);
    let init = first.request(
        0,
        "initialize",
        json!({"protocolVersion": "2025-11-25", "capabilities": {}}),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], json!("ccting"));
    assert_eq!(first.request(1, "ping", json!({}))["result"], json!({}));
    let lock = f.wait_for_lock();
    f.wait_until_listening();
    let server_pid = lock["pid"].as_i64().unwrap();
    assert_ne!(server_pid, first.child.borrow().id() as i64);
    assert_eq!(lock["version"], json!(env!("CARGO_PKG_VERSION")));

    // A second client joins the same server.
    let mut second = Launcher::start(&f, &[]);
    let call = second.request(
        2,
        "tools/call",
        json!({"name": "test_unregistered_lifecycle_probe", "arguments": {"projectPath": f.repo()}}),
    );
    assert_eq!(
        call["error"]["message"],
        json!("Unknown tool: test_unregistered_lifecycle_probe")
    );
    assert_eq!(f.server_lock().unwrap()["pid"], json!(server_pid));

    // The second client leaves; the server and the first client, which started it, carry on.
    assert_eq!(second.finish(), 0);
    let released = first.request(3, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert!(alive(server_pid));

    // Stop while the launcher that spawned the server still runs: the server removes its lock and socket and
    // exits, and is reaped rather than left a zombie a pid probe would take for live. Requests then fail
    // with the connection-closed reason while ping remains local. On a failure the server's log tells a server
    // killed before it logged "Shutting down" from one whose stop the backstop ended ("did not finish within").
    // SAFETY: signalling the test's own server process.
    unsafe { libc::kill(server_pid as libc::pid_t, libc::SIGTERM) };
    assert!(
        wait_until(|| (!alive(server_pid)).then_some(())).is_some(),
        "the server exits"
    );
    assert!(f.server_lock().is_none(), "the server removes its lock; server.log:\n{}", server_log(&f));
    assert!(
        !f.state().join("server.sock").exists(),
        "the server removes its socket; server.log:\n{}",
        server_log(&f)
    );
    let offline = first.request(4, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(offline["error"]["code"], -32603);
    assert_eq!(
        offline["error"]["message"],
        json!("the connection to the Ting server closed (it stopped or crashed).")
    );
    assert_eq!(first.request(5, "ping", json!({}))["result"], json!({}));
    assert_eq!(first.finish(), 0);
}

pub(super) fn validation_no_daemon_is_ignored_and_the_session_goes_through_the_server() {
    let _slot = process_slot(true);
    let f = Fixture::new("ignored-no-daemon");
    let mut client = Launcher::start_inner(&f, &[("CCTING_NO_DAEMON", "1")], true);
    let released = client.request(1, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    f.wait_for_lock();
    let (code, stderr) = client.finish_with_stderr();
    assert_eq!(code, 0);
    assert_eq!(stderr.lines().filter(|line| *line == "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.").count(), 1, "{stderr}");
}

pub(super) fn validation_the_server_outlives_the_launcher_that_started_it() {
    let _slot = process_slot(true);
    let f = Fixture::new("outlive");
    let mut first = Launcher::start(&f, &[]);
    assert_eq!(first.request(1, "ping", json!({}))["result"], json!({}));
    let server_pid = f.wait_for_lock()["pid"].as_i64().unwrap();
    let mut second = Launcher::start(&f, &[]);
    assert_eq!(second.request(1, "ping", json!({}))["result"], json!({}));
    assert_eq!(first.finish(), 0);
    // Still the same server, and still serving the client that joined it.
    let released = second.request(2, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert!(alive(server_pid));
    assert_eq!(f.server_lock().unwrap()["pid"], json!(server_pid));
    assert_eq!(second.finish(), 0);
}

pub(super) fn validation_a_launch_that_never_hears_a_byte_shuts_itself_down() {
    let _slot = process_slot(true);
    let f = Fixture::new("abandoned");
    let extra = [
        ("CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS", "200"),
    ];
    // Its stdin stays open, as a host that killed the launcher chain but kept the pipes leaves it.
    let silent = Launcher::start(&f, &extra);
    let exited = wait_until(|| silent.child.borrow_mut().try_wait().unwrap());
    assert_eq!(exited.expect("the abandoned launch exits").code(), Some(0));
}
