//! PID publication and record validation precede any process inspection.
use super::fork_stop_tests::fork_setup;
use super::clean_command;
use std::io::{Read, Write};
use std::process::Stdio;
use crate::test_dir::TestDir;
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn cleanup_ownership_fake_fork_pid_file_is_complete_once_it_exists() {
    let root = TestDir::new("cleanup-own-pid-complete");
    let (fork, state, env) = fork_setup(&root.path);
    let mut child = clean_command("node", &env)
        .arg(fork.join("dist/bin/codegraph.js"))
        .args(["hold", "builder"])
        .arg(&state)
        .arg("publish")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn().unwrap();
    let pid = child.id();
    let mut ready = [0; 5];
    child.stdout.take().unwrap().read_exact(&mut ready).unwrap();
    assert_eq!(&ready, b"ready");
    let pid_file = state.join("builder.pid");
    assert_eq!(fs::metadata(state.join("builder.pid.tmp")).unwrap().len(), 0);
    assert!(!pid_file.try_exists().unwrap());
    child.stdin.take().unwrap().write_all(b"publish").unwrap();
    assert!(child.wait().unwrap().success());
    let text = fs::read_to_string(&pid_file).unwrap_or_default();
    let named = serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v["pid"].as_u64());
    assert_eq!(
        named,
        Some(u64::from(pid)),
        "the builder pid file existed before it named the builder's pid: {text:?}"
    );
}

fn fork_stop(root: &TestDir, env: &[(String, String)]) -> std::process::Output {
    let tool = super::install_stop::install_stop(&root.path);
    clean_command("node", env).arg(tool.join("stop_owned.mjs")).output().unwrap()
}

#[test]
fn cleanup_ownership_fork_stop_fails_when_a_builder_pid_file_is_unreadable() {
    let root = TestDir::new("cleanup-own-pid-unreadable");
    let (_, state, env) = fork_setup(&root.path);
    let pid_file = state.join("builder.pid");
    fs::write(&pid_file, r#"{"pid":101}"#).unwrap();
    fs::set_permissions(&pid_file, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(
        fs::read(&pid_file).is_err(),
        "the builder pid file is still readable, so the case is not made"
    );
    let stop = fork_stop(&root, &env);
    assert_ne!(
        stop.status.code(), Some(0),
        "stop_owned reported success with an unreadable builder pid file: {}",
        String::from_utf8_lossy(&stop.stderr)
    );
}

#[test]
fn cleanup_ownership_fork_stop_with_no_pid_file_has_nothing_to_stop() {
    // This fixture starts no processes and writes no PID records. Missing records need no signal;
    // malformed or unreadable records must instead fail because their identity is unknown.
    let root = TestDir::new("cleanup-own-pid-none");
    let (_fork, _state, env) = fork_setup(&root.path);
    let stop = fork_stop(&root, &env);
    assert_eq!(
        stop.status.code(), Some(0),
        "stop_owned failed with no pid file to read: {}",
        String::from_utf8_lossy(&stop.stderr)
    );
}
