use super::*;

#[test]
fn validation_a_proxy_whose_server_was_stopped_starts_and_attaches_to_a_new_one() {
    let _slot = process_slot(true);
    let f = Fixture::new("reattach");
    let mut client = Launcher::start(&f, &[("CCTING_DAEMON_RETRY_MS", "50")]);
    let release = json!({"root": f.repo()});
    let reply = client.request(1, "ccting/releaseProject", release.clone());
    assert_eq!(reply["result"], json!({"released": true}));
    let first_pid = f.wait_for_lock()["pid"].clone();
    let (code, _) = daemon(&f.state(), &["--stop"]);
    assert_eq!(code, 0);
    // While offline the request has no server to answer it; once the proxy has started and attached a new one,
    // it is the server's again.
    let mut id = 1;
    let attached = wait_until(|| {
        id += 1;
        let reply = client.request(id, "ccting/releaseProject", release.clone());
        (reply["result"] == json!({"released": true})).then_some(())
    });
    assert!(attached.is_some(), "the proxy attached to a new server");
    let second = f.server_lock().expect("a new server holds the lock");
    assert_ne!(second["pid"], first_pid);
    assert_eq!(client.finish(), 0);
}

/// Runs `<program> daemon <args>` against `state`; the exit code and stdout.
pub(super) fn daemon(state: &Path, args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
        .arg("daemon")
        .args(args)
        .env("CCTING_STATE_DIR", state)
        .stderr(Stdio::null())
        .output()
        .expect("run ccting daemon");
    let stdout = String::from_utf8(out.stdout).unwrap();
    (out.status.code().unwrap_or(-1), stdout)
}

pub(super) fn validation_daemon_shows_the_server_and_stop_ends_it() {
    let _slot = process_slot(true);
    let f = Fixture::new("control");
    let mut client = Launcher::start(&f, &[("CCTING_DAEMON_RETRY_MS", "0")]);
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    let server_pid = f.wait_for_lock()["pid"].as_i64().unwrap();
    // The lock is published before the server answers its first hello; wait for it to answer.
    let shown = wait_until(|| {
        let (code, out) = daemon(&f.state(), &[]);
        (code == 0 && out.starts_with("pid ")).then_some(out)
    })
    .expect("daemon shows the server");
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        shown.starts_with(&format!("pid {server_pid}  v{version}  up ")),
        "{shown}"
    );
    assert!(shown.contains("\nsocket: "), "{shown}");
    let (code, out) = daemon(&f.state(), &["--stop"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(&format!(
            "Stopped the Ting server (pid {server_pid}, v{version})."
        )),
        "{out}"
    );
    assert!(!alive(server_pid));
    assert!(f.server_lock().is_none());
    let (code, out) = daemon(&f.state(), &[]);
    assert_eq!(code, 0);
    assert!(out.contains("No Ting server running."), "{out}");
    assert_eq!(client.request(2, "ping", json!({}))["result"], json!({}));
    assert_eq!(client.finish(), 0);
}
