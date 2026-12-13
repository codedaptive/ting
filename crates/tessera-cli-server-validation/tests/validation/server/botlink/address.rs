use super::*;

#[cfg(unix)]
pub(crate) fn validation_a_non_local_address_is_refused_with_64_and_nothing_starts() {
    let _slot = process_slot(true);
    let r = crate::repo::Repo::new("botlink-refused");
    let state = r.dir.join("state");
    let _server = StopServer {
        state: state.clone(),
        created: SystemTime::now(),
    };
    for args in [
        &["botlink", "ping", "--socket", "http://example.com:4242"][..],
        &["botlink", "list", "--socket", "10.0.0.1:4242"],
        &["botlink", "call", "explore", "--http", "http://example.com"],
    ] {
        let (code, out) = run(&ccting(), args, &r.repo(), &state, &[]);
        assert_eq!(code, 64, "{args:?}");
        assert_eq!(out.unwrap()["ok"], json!(false), "{args:?}");
    }
    assert!(!state.exists(), "no server was started");
}

#[cfg(unix)]
pub(crate) fn validation_a_link_named_program_botlink_starts_the_machine_server_when_none_runs() {
    let _slot = process_slot(true);
    let r = crate::repo::Repo::new("botlink-argv0");
    let state = r.dir.join("state");
    let link = r.dir.join(format!("{}-botLink", shared::PROGRAM_NAME));
    std::os::unix::fs::symlink(ccting(), &link).unwrap();
    let _server = StopServer {
        state: state.clone(),
        created: SystemTime::now(),
    };
    let (code, out) = run(&link, &["ping"], &r.repo(), &state, &[]);
    assert_eq!(code, 0, "{out:?}");
    let out = out.unwrap();
    assert_eq!(out["transport"], json!("socket"));
    // The binary's own server lists exactly explore for a session without an explicit allowlist.
    assert_eq!(out["toolCount"], json!(1));
    let (code, out) = run(&link, &["botlink", "list"], &r.repo(), &state, &[]);
    assert_eq!(code, 0, "{out:?}");
    let out = out.unwrap();
    let tools = out["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1, "{out}");
    assert_eq!(tools[0]["name"], json!("explore"), "{out}");
    assert!(!tools[0]["description"].as_str().unwrap().is_empty());
    assert!(tools[0]["inputSchema"].is_object());
    assert_eq!(tools[0]["inputSchema"]["type"], json!("object"));
}

#[cfg(unix)]
/// Waits for this guard's discoverable servers to exit before Repo deletes their state directory.
struct StopServer {
    state: PathBuf,
    created: SystemTime,
}

#[cfg(unix)]
impl Drop for StopServer {
    fn drop(&mut self) {
        crate::server::stop_servers::stop_servers_of(&self.state, self.created);
    }
}
