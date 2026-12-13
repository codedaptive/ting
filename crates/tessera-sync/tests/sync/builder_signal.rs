//! Signal shutdown of the actual builder command.
//!
//! Uses `unsafe` 2 times: libc::kill, since std has no API to send SIGTERM to a child.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::builder_process_support::{big_cold_build_fixture, builder_log, builder_pid_file, job_ended_ok, wait_until, LIMIT};
use crate::support::temp_tree;
use crate::test_child::TestChild;

#[test]
fn rit_sigterm_exits_before_the_running_cold_build_and_long_grace() {
    let tree = temp_tree("builder-sigterm-cold");
    let state = tree.root.join("state");
    let repo = tree.root.join("repo");
    big_cold_build_fixture(&repo);
    let root = repo.to_string_lossy().into_owned();
    // The child gets a temp home so it never judges roots against the real one.
    let home = tree.root.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let mut child = TestChild(command()
        .env("HOME", &home)
        .env("CCTING_STATE_DIR", &state)
        .env("CCTING_BUILDER_EXIT_GRACE_MS", "120000")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn().unwrap());
    let stdout = child.0.stdout.take().unwrap();
    let (ready, received) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if line.contains("\"op\":\"ready\"") { let _ = ready.send(()); }
        }
    });
    received.recv_timeout(LIMIT).expect("builder announced ready");
    writeln!(child.0.stdin.as_mut().unwrap(), "{}", serde_json::json!({"id": 1, "op": "ensure", "projectPath": root})).unwrap();
    assert!(wait_until(|| builder_log(&state).iter().any(|line| line.contains(" job start cold-build "))));
    assert!(!job_ended_ok(&state, "cold-build", &root), "cold build must still be running before SIGTERM");
    // LIMIT is only a hang guard; the unfinished job establishes the shutdown order.
    let started = Instant::now();
    // SAFETY: this pid belongs to the owned child and SIGTERM is valid.
    assert_eq!(unsafe { libc::kill(i32::try_from(child.0.id()).unwrap(), libc::SIGTERM) }, 0);
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() { break status; }
        assert!(started.elapsed() < LIMIT, "builder did not exit within LIMIT");
        std::thread::sleep(Duration::from_millis(25));
    };
    assert_eq!(status.code(), Some(0));
    assert_eq!(builder_pid_file(&state), None);
    assert!(!job_ended_ok(&state, "cold-build", &root), "SIGTERM must not wait for the cold build");
}

#[test]
fn sigterm_exits_zero_and_removes_builder_pid() {
    if std::env::var_os("CCTING_SIGNAL_TEST_CHILD").is_some() {
        return builder_command();
    }
    let tree = temp_tree("builder-sigterm");
    let state = tree.root.join("state");
    let home = tree.root.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let mut child = TestChild(command()
        .env("HOME", &home)
        .env("CCTING_STATE_DIR", &state)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn().unwrap());
    let stdout = child.0.stdout.take().unwrap();
    let (ready, received) = mpsc::channel();
    std::thread::spawn(move || {
        let found = BufReader::new(stdout).lines().map_while(Result::ok).any(|line| line.contains("\"op\":\"ready\""));
        let _ = ready.send(found);
    });
    assert!(received.recv_timeout(LIMIT).unwrap(), "builder did not announce ready");
    let pid = child.0.id();
    assert_eq!(builder_pid_file(&state), Some(u64::from(pid)));
    // SAFETY: pid is the still-owned child process and SIGTERM is a valid signal.
    assert_eq!(unsafe { libc::kill(i32::try_from(pid).unwrap(), libc::SIGTERM) }, 0);
    // LIMIT is only a hang guard while the child exits.
    let deadline = Instant::now() + LIMIT;
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() { break status; }
        assert!(Instant::now() < deadline, "builder did not exit within LIMIT");
        std::thread::sleep(Duration::from_millis(25));
    };
    assert_eq!(status.code(), Some(0), "SIGTERM must be handled rather than terminate the process");
    assert_eq!(builder_pid_file(&state), None, "builder.pid is removed before exit");
}

/// Run the production builder command with the signal tests' own home and state directory.
fn command() -> Command {
    let mut child = Command::new(std::env::current_exe().unwrap());
    child.env("CCTING_SIGNAL_TEST_CHILD", "1")
        .args(["--exact", "builder_signal::sigterm_exits_zero_and_removes_builder_pid", "--nocapture", "-q"]);
    child
}

fn builder_command() {
    let env = ::cli_support_server::ServeEnv::from_process(&|key| std::env::var(key).ok(), std::process::id());
    std::process::exit(::cli_host_server::builder_command(
        &env, std::io::stdin(), std::io::stdout(), &mut std::io::stderr(),
    ));
}
