use super::*;

pub(super) fn validation_a_launcher_replaces_a_server_of_an_older_release() {
    let _slot = process_slot(true);
    use std::os::unix::fs::MetadataExt;
    use std::os::unix::net::UnixListener;
    let f = Fixture::new("older");
    std::fs::create_dir_all(f.state()).unwrap();
    // The "older server": a process to stop, and a socket answering with a hello naming it and an old version.
    // The socket a server of this state dir binds first (a temp-dir path when the state dir's is too long).
    let paths = ::ccsrv_daemon::ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &f.state()).unwrap();
    let socket = paths.sockets[0].clone();
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).unwrap();
    let mut old = ManagedChild(Command::new("sleep").arg("30").spawn().unwrap());
    let old_pid = old.0.id();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            use ccsrv_daemon::ServerHello;
            use server_host_proxy::daemon::TING;
            let hello = ServerHello {
                version: "0.0.1".into(), pid: old_pid, socket_path: String::new(), protocol: 1,
            }.to_line(&TING);
            let _ = writeln!(stream, "{}", hello.trim_end());
        }
    });
    let meta = std::fs::metadata(f.state()).unwrap();
    let lock = json!({
        "pid": old_pid,
        "version": "0.0.1",
        "socketPath": socket,
        "startedAt": 1,
        "stateDir": f.state(),
        "stateId": format!("{}:{}", meta.dev(), meta.ino()),
    });
    std::fs::write(f.state().join("server.pid"), lock.to_string()).unwrap();

    // Reap the stand-in while the launcher waits for its exit. On unwind the sender
    // drops, letting the scope join the poller before ManagedChild kills any survivor.
    let client = std::thread::scope(|scope| {
        let (cancel, stopped) = channel::<()>();
        let reaped = scope.spawn(move || loop {
            if let Some(status) = old.wait_for_exit(Duration::from_millis(10)) {
                return Some(status);
            }
            if stopped.try_recv().is_err_and(|e| e == std::sync::mpsc::TryRecvError::Disconnected) {
                return None;
            }
        });
        let mut client = Launcher::start(&f, &[]);
        assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
        assert!(!reaped.join().unwrap().unwrap().success());
        drop(cancel);
        client
    });
    let new = wait_until(|| f.server_lock().filter(|l| l["pid"] != json!(old_pid)))
        .expect("a server from this install takes the lock");
    assert_eq!(new["version"], json!(env!("CARGO_PKG_VERSION")));
    assert_eq!(client.finish(), 0);
}

pub(super) fn validation_a_lock_naming_a_live_process_that_is_not_the_server_is_taken_over() {
    let _slot = process_slot(true);
    use std::os::unix::fs::MetadataExt;
    let f = Fixture::new("takeover");
    std::fs::create_dir_all(f.state()).unwrap();
    let meta = std::fs::metadata(f.state()).unwrap();
    // This test process is alive, started long ago by the record, and answers no hello on the socket named.
    let stale = json!({
        "pid": std::process::id(),
        "version": env!("CARGO_PKG_VERSION"),
        "socketPath": f.state().join("nothing.sock"),
        "startedAt": 1,
        "stateDir": f.state(),
        "stateId": format!("{}:{}", meta.dev(), meta.ino()),
    });
    std::fs::write(f.state().join("server.pid"), stale.to_string()).unwrap();
    let mut client = Launcher::start(&f, &[]);
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    let lock = wait_until(|| {
        f.server_lock()
            .filter(|l| l["pid"] != json!(std::process::id()))
    })
    .expect("a new server takes the lock");
    assert!(alive(lock["pid"].as_i64().unwrap()));
    let released = client.request(2, "ccting/releaseProject", json!({"root": f.repo()}));
    assert_eq!(released["result"], json!({"released": true}));
    assert_eq!(client.finish(), 0);
}
