//! `serve --mcp` as hosts run it: real processes over a real socket. Each test has its own state dir
//! (`CCTING_STATE_DIR`), so the machine's own server is never touched. A deliberately unregistered tool
//! probe proves request routing by its "Unknown tool" answer without triggering indexing.
#![cfg(unix)]

mod clients;
use clients::*;
mod daemon;
use daemon::*;
mod replacement;
use replacement::*;
mod cleanup;
use cleanup::*;
mod shutdown;

use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant, SystemTime};

// A hang guard under machine load, not a bound under test.
const HANG_GUARD: Duration = Duration::from_secs(60);

mod launcher;
use launcher::*;

/// A one-commit repository and state path. The server writes its lock before it binds its socket and starts
/// serving, so a test that signals the server or removes the state dir first waits for it to log that it is
/// listening (`wait_until_listening`). Cleanup kills and reaps launchers, then waits for discoverable
/// servers before Repo deletes the state dir; it also runs when a test unwinds.
struct Fixture {
    r: crate::repo::Repo,
    created: SystemTime,
    launchers: RefCell<Vec<Rc<RefCell<Child>>>>,
}

impl Fixture {
    fn new(tag: &str) -> Fixture {
        Fixture {
            created: SystemTime::now(),
            r: crate::repo::Repo::new(&format!("proc-{tag}")),
            launchers: RefCell::new(Vec::new()),
        }
    }
    fn repo(&self) -> PathBuf {
        self.r.repo()
    }
    fn state(&self) -> PathBuf {
        self.r.dir.join("state")
    }
    fn server_lock(&self) -> Option<Value> {
        let raw = std::fs::read_to_string(self.state().join("server.pid")).ok()?;
        serde_json::from_str(&raw).ok()
    }
    fn wait_for_lock(&self) -> Value {
        wait_until(|| self.server_lock()).expect("the server publishes its lock")
    }
    fn wait_until_listening(&self) {
        wait_until(|| server_log(self).contains("Listening on").then_some(()))
            .expect("the server logs that it is listening");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for child in self.launchers.get_mut() {
            stop_launcher(&mut child.borrow_mut());
        }
        crate::server::stop_servers::stop_servers_of(&self.state(), self.created);
    }
}

fn wait_until<T>(mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + HANG_GUARD;
    while Instant::now() < deadline {
        if let Some(found) = probe() {
            return Some(found);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

fn server_log(f: &Fixture) -> String {
    std::fs::read_to_string(f.state().join("server.log")).unwrap_or_default()
}

fn alive(pid: i64) -> bool {
    // SAFETY: signal 0 only checks that the process exists.
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

fn validation_a_test_that_panics_before_its_server_published_leaves_no_process() {
    let _slot = process_slot(true);
    let mut state = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let f = Fixture::new("panic-before-publish");
        state = Some(f.state());
        let _launcher = Launcher::start(&f, &[]);
        panic!("simulate a failing test before publication");
    }));
    assert!(result.is_err());
    // A fork not yet exec'd when the launcher is killed cannot be seen by the guard: an accepted leftover.
    assert!(crate::server::stop_servers::servers_of(&state.unwrap()).is_empty());
}

#[test]
fn launcher_lifetime_replacement_and_control() {
    check_cases![
        validation_no_daemon_is_ignored_and_the_session_goes_through_the_server,
        validation_the_server_outlives_the_launcher_that_started_it,
        validation_a_launch_that_never_hears_a_byte_shuts_itself_down,
        validation_daemon_shows_the_server_and_stop_ends_it,
        validation_a_launcher_replaces_a_server_of_an_older_release,
        validation_a_lock_naming_a_live_process_that_is_not_the_server_is_taken_over,
    ];
}

#[test]
fn process_identification_and_panic_cleanup() {
    check_cases![
        super::stop_servers_tests::server_process_identification,
        validation_a_test_that_panics_after_its_server_started_leaves_no_process,
        validation_a_test_that_panics_before_its_server_published_leaves_no_process,
    ];
}
