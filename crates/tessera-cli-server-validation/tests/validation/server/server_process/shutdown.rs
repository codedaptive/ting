use super::*;

struct HeldDiscovery {
    fifo: PathBuf,
    writer: Option<std::fs::File>,
    pid: i64,
}

impl Drop for HeldDiscovery {
    fn drop(&mut self) {
        use std::os::unix::fs::OpenOptionsExt;
        let reader = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&self.fifo);
        let writer = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&self.fifo);
        let _ = std::fs::remove_file(&self.fifo);
        drop(self.writer.take());
        drop(writer);
        drop(reader);
        if alive(self.pid) {
            // SAFETY: this is the server owned by this test.
            unsafe { libc::kill(self.pid as libc::pid_t, libc::SIGKILL) };
        }
    }
}

fn hold_discovery(f: &Fixture, client: &mut Launcher, pid: i64) -> HeldDiscovery {
    use std::os::unix::fs::OpenOptionsExt;
    let fifo = f.repo().join(".gitignore");
    let mut held = HeldDiscovery {
        fifo,
        writer: None,
        pid,
    };
    assert!(Command::new("mkfifo")
        .arg(&held.fifo)
        .status()
        .unwrap()
        .success());
    let reply = client.request(2, "tools/call", json!({"name": "status", "arguments": {"projectPath": f.repo()}}));
    assert!(reply.get("result").is_some(), "status call failed: {reply}");
    held.writer = wait_until(|| {
        match std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&held.fifo)
        {
            Ok(writer) => Some(writer),
            Err(error) if error.raw_os_error() == Some(libc::ENXIO) => None,
            Err(error) => panic!("opening FIFO writer: {error}"),
        }
    });
    assert!(
        held.writer.is_some(),
        "status measurement did not open the FIFO"
    );
    held
}

fn indexed_server(f: &Fixture) -> (Launcher, i64) {
    let output = Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
        .args(["init", "--yes"])
        .current_dir(f.repo())
        .env("CCTING_STATE_DIR", f.state())
        .env_remove("CCTING_NO_DAEMON")
        .env_remove("CCTING_DIR")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "index failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut client = Launcher::start(f, &[]);
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    let pid = f.wait_for_lock()["pid"].as_i64().unwrap();
    (client, pid)
}

fn signal_server(pid: i64) {
    // SAFETY: the pid is the server started by this test.
    assert_eq!(unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) }, 0);
}

#[test]
fn validation_a_server_whose_stop_hangs_exits_within_the_backstop() {
    let _slot = process_slot(true);
    let f = Fixture::new("stop-backstop");
    let (mut client, pid) = indexed_server(&f);
    let _held = hold_discovery(&f, &mut client, pid);
    signal_server(pid);
    let deadline = Instant::now() + Duration::from_secs(30);
    while alive(pid) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        !alive(pid),
        "server did not exit within the shutdown hang guard"
    );
    assert!(
        server_log(&f).contains("did not finish within"),
        "{}",
        server_log(&f)
    );
}

#[test]
fn validation_a_second_sigterm_ends_a_server_whose_stop_hangs() {
    let _slot = process_slot(true);
    let f = Fixture::new("stop-repeat");
    let (mut client, pid) = indexed_server(&f);
    let _held = hold_discovery(&f, &mut client, pid);
    signal_server(pid);
    assert!(wait_until(|| server_log(&f).contains("Shutting down").then_some(())).is_some());
    signal_server(pid);
    assert!(
        wait_until(|| (!alive(pid)).then_some(())).is_some(),
        "server did not exit within the hang guard after the second SIGTERM"
    );
    let log = std::fs::read_to_string(f.state().join("server.log"))
        .expect("read server log after the second SIGTERM");
    assert!(log.contains("Shutting down"), "server did not log shutdown: {log}");
    assert!(
        !log.contains("did not finish within"),
        "the 8 s shutdown backstop, not the second SIGTERM, ended the server: {log}"
    );
}
