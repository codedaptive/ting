//! The builder as a process, through `BuilderClient`, on temp repositories: the client spawns the builder (this test
//! binary run on `rit_builder_child`, which calls `run_builder`) and an `ensure` of a fresh repository goes `building`, then
//! `ready`, the locks naming the builder's pid; a builder killed with SIGKILL is restarted after the backoff, a request
//! made while it is down waits for the new one and is answered, and the held roots are taken up again with no
//! further call; closing the pipe while a cold build is held at its start waits for that job: a request queued
//! behind it is answered "stopping" before the build is let go, and the builder exits 0 only after the build ends;
//! a zero-grace close exits 0 and removes `builder.pid` even before its job ends. The hang watchdog the pipe-close
//! test runs under kills a child that outlives its bound and leaves alone one whose watchdog was cancelled.
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::Command;
#[cfg(unix)]
use std::process::ExitStatus;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;
use ::builder_process_host::run_builder;
use ::builder_process_client::BuilderClientTimings;
use ::builder_queue::{BuilderQueue, QueueState, SystemClock, BUILDER_QUEUE_FILENAME};
use ::builder_protocol::EnsureOutcome;
use crate::builder_process_support::{
    builder_log, builder_pid_file, client_options, force_kill, index, job_ended_ok, process_options,
    queue_lease_free, spawn_builder, wait_until, writer_pid, BUILDER_STATE_DIR, LIMIT,
};
use crate::support::{temp_tree, write};
use crate::{test_child::TestChild, test_client::TestClient};

// Only the pipe-close test's child gets this path; each cold build it runs is held at its start until the parent
// creates the file.
const COLD_BUILD_GATE: &str = "CCTING_BUILDER_PROCESS_TEST_COLD_BUILD_GATE";

#[cfg(unix)]
#[test]
fn rit_a_killed_builder_is_restarted_answers_the_request_that_waited_and_holds_the_roots_again() {
    let tree = temp_tree("builder-process-kill");
    let (a, b, state) = (tree.root.join("a"), tree.root.join("b"), tree.root.join("state"));
    write(&a, "src/a.rs", "pub fn a() {}\n");
    write(&b, "src/b.rs", "pub fn b() {}\n");
    index(&a);
    index(&b);
    let (root_a, root_b) = (a.to_string_lossy().into_owned(), b.to_string_lossy().into_owned());
    // The default up wait: it covers the replacement's wait for the dead builder's queue lease.
    let guard = TestClient::start(client_options(&state, BuilderClientTimings::default().up_wait));
    let client = guard.client.as_ref().unwrap();
    assert_eq!(client.ensure(&root_a, None), EnsureOutcome::Ready { root: root_a.clone() });
    assert_eq!(client.ensure(&root_b, None), EnsureOutcome::Ready { root: root_b.clone() });
    client.caught_up(&root_a);
    let killed = client.pid().unwrap();
    assert_eq!(writer_pid(&a), Some(killed));

    assert!(Command::new("kill").args(["-9", &killed.to_string()]).status().unwrap().success());
    assert!(wait_until(|| client.pid() != Some(killed)), "the client saw the exit");
    // The replacement is not up before the dead lease lapses: this request waits for it, then is answered.
    assert_eq!(client.ensure(&root_b, None), EnsureOutcome::Ready { root: root_b.clone() });
    let replacement = client.pid().expect("a new builder runs");
    assert_ne!(replacement, killed);

    assert!(wait_until(|| writer_pid(&a) == Some(replacement)), "root a is held again with no further call");
    assert!(wait_until(|| client.freshness(&root_a).is_some()));
    assert_eq!(builder_pid_file(&state), Some(u64::from(replacement)), "the dead builder's lock was taken over");
}

// Hang guard far above load for a builder child's stdout and exit, and for a cancelled watchdog to finish.
// For the child waits, the watchdog attempts a kill on timeout so a blocked read or wait can return and fail.
const CHILD_HANG: Duration = Duration::from_secs(600);

/// Attempts to force-kill `pid` (`kill -9` on unix, `taskkill /F` on windows) once `bound` passes with nothing
/// sent on the returned sender and the sender still alive; a send or a drop cancels it. Returns the watchdog thread,
/// whose result says whether it attempted the kill, and a receiver that disconnects as the thread ends, so a test can
/// bound its wait before joining (`JoinHandle::join` takes no timeout).
fn kill_after(pid: u32, bound: Duration) -> (mpsc::Sender<()>, JoinHandle<bool>, mpsc::Receiver<()>) {
    let (cancel, cancelled) = mpsc::channel();
    let (finished, ended) = mpsc::channel::<()>();
    let thread = std::thread::spawn(move || {
        let _finished = finished;
        if let Err(RecvTimeoutError::Timeout) = cancelled.recv_timeout(bound) {
            eprintln!("hang guard: child pid {pid} neither answered nor exited in {bound:?}; killing it");
            force_kill(pid);
            return true;
        }
        false
    });
    (cancel, thread, ended)
}

/// Polls `child` every 25 ms until it exits or `bound` has elapsed, returning its status or `None`.
/// Polling bounds the wait because the watchdog's kill attempt may not make the child exit.
#[cfg(unix)]
fn exit_within(child: &mut TestChild, bound: Duration) -> Option<ExitStatus> {
    let deadline = Instant::now() + bound;
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            return Some(status);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

mod shutdown;

/// The builder process of the tests above: `run_builder` on this process's stdin and stdout, its exit code this
/// process's. Given a gate path in `COLD_BUILD_GATE`,
/// it writes each cold build's start line to `builder.log`, then holds that job until the gate file exists.
/// With `BUILDER_NO_WATCH` set, it disables the live watcher through the watch policy probe.
fn rit_builder_child() {
    let state_dir = std::env::var_os(BUILDER_STATE_DIR).unwrap();
    let mut options = process_options(Path::new(&state_dir));
    if std::env::var_os(crate::builder_process_support::BUILDER_NO_WATCH).is_some() {
        let watch_options = options.service.watch_options.clone();
        options.service.watch_options = Arc::new(move || {
            let mut options = watch_options();
            let env = options.watch.probe.env.get_or_insert_with(Default::default);
            env.insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
    }
    if let Some(gate) = std::env::var_os(COLD_BUILD_GATE) {
        let job_log = options.service.job_log.clone();
        // The runner writes a job's start line with the service lock released, right before running it
        // (run_jobs.rs:32-34), so waiting here holds the leased cold build. The gate is made by the parent, another
        // process with no event to wait on: this 25 ms poll is the only wait on it.
        options.service.job_log = Arc::new(move |line: &str| {
            job_log(line);
            while line.contains(" job start cold-build ") && !Path::new(&gate).is_file() {
                std::thread::sleep(Duration::from_millis(25));
            }
        });
    }
    let code = run_builder(std::io::stdin(), std::io::stdout(), options);
    std::process::exit(code);
}

mod client;

pub(crate) fn cases(cases: &mut crate::Cases) {
    client::cases(cases);
}
