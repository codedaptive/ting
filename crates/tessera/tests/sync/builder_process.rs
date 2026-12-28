// codechi:test rit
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

use ::builder_process::run_builder;
use ::builder_process::BuilderClientTimings;
use ::builder::BuilderQueue;
use ::builder::EnsureOutcome;
use ::builder::QueueState;
use ::builder::SystemClock;
use ::builder::BUILDER_QUEUE_FILENAME;

use crate::builder_process_support::{
    builder_log, builder_pid_file, client_options, force_kill, index, job_ended_ok, process_options,
    queue_lease_free, spawn_builder, wait_until, writer_pid, BUILDER_STATE_DIR, LIMIT,
};
use crate::support::{temp_tree, write};
use crate::test_child::TestChild;
use crate::test_client::TestClient;

// Only the pipe-close test's child gets this path; each cold build it runs is held at its start until the parent
// creates the file.
const COLD_BUILD_GATE: &str = "CCTING_BUILDER_PROCESS_TEST_COLD_BUILD_GATE";
pub(crate) const IDLE_EXIT_MS: &str = "CCTING_BUILDER_IDLE_EXIT_MS";

#[test]
fn rit_the_client_spawns_the_builder_and_ensure_goes_building_then_ready() {
    let tree = temp_tree("builder-process");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(client_options(&state, Duration::from_secs(20)));
    let client = guard.client.as_ref().unwrap();

    assert_eq!(client.ensure(&root, None), EnsureOutcome::Building { root: root.clone() });
    assert!(wait_until(|| job_ended_ok(&state, "cold-build", &root)), "{:?}", builder_log(&state));
    assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });
    client.caught_up(&root);
    let pid = client.pid().expect("the builder runs");
    assert_ne!(pid, std::process::id());
    assert_eq!(writer_pid(&repo), Some(pid), "the builder holds writer.pid");
    assert_eq!(builder_pid_file(&state), Some(u64::from(pid)), "builder.pid names it");
    assert!(wait_until(|| client.freshness(&root).is_some_and(|f| f.watching)));

    client.stop();
    assert_eq!(client.pid(), None);
    // writer.pid may outlive the exit (teardown is bounded by HOLD_TEARDOWN, then process::exit); release_root
    // freeing it is proven in crates/builder/src/builder/release_root_tests.rs:30 and :70.
    assert_eq!(builder_pid_file(&state), None);
}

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

#[test]
fn zit_index_in_uses_the_requested_folder_and_quiet_flag() {
    let mut failed = Vec::new();
    for (name, folder, quiet) in [
        ("default-quiet", None, true),
        ("default-loud", None, false),
        ("named-quiet", Some("cg-alt"), true),
        ("named-loud", Some("cg-alt"), false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree(&format!("index-in-{name}"));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = TestClient::start(client_options(&tree.root.join("state"), LIMIT));
            let client = guard.client.as_ref().unwrap();
            assert!(matches!(client.init_in(root, folder).unwrap(), ::builder::InitAnswer::Built { .. }), "{name}");
            let selected = ::store::location::index_dir_in(&repo, folder);
            let other = ::store::location::index_dir_in(&repo, if folder.is_some() { None } else { Some("cg-alt") });
            std::fs::create_dir_all(&other).unwrap();
            std::fs::write(selected.join("errors.log"), b"selected\n").unwrap();
            std::fs::write(other.join("errors.log"), b"other\n").unwrap();
            let answer = client.index_in(root, folder, quiet).unwrap();
            assert!(answer.success, "{name}: {answer:?}");
            assert_eq!(std::fs::read(other.join("errors.log")).unwrap(), b"other\n", "{name}");
            if quiet {
                assert_eq!(std::fs::read(selected.join("errors.log")).unwrap(), b"selected\n", "{name}");
            } else {
                assert!(!selected.join("errors.log").exists(), "{name}");
            }
        });
        if result.is_err() { failed.push(name); } else { eprintln!("{name}: PASS"); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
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

#[cfg(unix)]
#[test]
fn the_hang_watchdog_kills_a_child_that_outlives_its_bound() {
    let mut child = TestChild(Command::new("sleep").arg("60").spawn().unwrap());
    let _watchdog = kill_after(child.0.id(), Duration::from_millis(50));

    let status = exit_within(&mut child, LIMIT).expect("the watchdog killed the child within LIMIT");
    assert_eq!((status.code(), status.signal()), (None, Some(9)), "the child died of SIGKILL: {status:?}");
}

#[test]
fn a_cancelled_watchdog_leaves_the_child_alone() {
    let mut child = TestChild(Command::new("sleep").arg("60").spawn().unwrap());
    // A bound far above load gives a scheduler-delayed cancellation time to arrive before the timeout.
    // If cancellation is ignored, the watchdog attempts a kill at `LIMIT`, within the `CHILD_HANG` guard.
    let (cancel, watchdog, ended) = kill_after(child.0.id(), LIMIT);
    drop(cancel);

    // Disconnection marks the watchdog's exit path, after any kill attempt; joining checks its result and panic status.
    assert_eq!(ended.recv_timeout(CHILD_HANG), Err(RecvTimeoutError::Disconnected), "hang guard: the watchdog ran on");
    assert!(!watchdog.join().expect("the watchdog thread panicked"), "the cancelled watchdog sent no kill");
    assert_eq!(child.0.try_wait().unwrap(), None, "the cancelled watchdog left it running");
}

#[cfg(unix)]
#[test]
fn zit_builder_idle_exits_after_losing_a_held_database() {
    let tree = temp_tree("builder-process-stale-hold");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let mut child = spawn_builder(&state, None, &[(IDLE_EXIT_MS, Path::new("1000"))]);
    let _watchdog = kill_after(child.0.id(), CHILD_HANG);
    let mut stdin = child.0.stdin.take().unwrap();
    let mut lines = BufReader::new(child.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|l| l.contains("\"op\":\"ready\"")));
    writeln!(stdin, "{}", serde_json::json!({ "id": 1, "op": "ensure", "projectPath": repo })).unwrap();
    assert!(crate::builder_process_support::wait_for(|| job_ended_ok(&state, "catch-up", repo.to_str().unwrap())));
    assert_eq!(writer_pid(&repo), Some(child.0.id()));
    std::fs::remove_file(::store::location::database_path(&repo)).unwrap();
    let code = exit_within(&mut child, LIMIT).and_then(|status| status.code());
    if code != Some(3) {
        let db = ::store::location::database_path(&repo);
        eprintln!("DIAG builder.log:\n{}", builder_log(&state).join("\n"));
        eprintln!("DIAG db exists: {} ({})", db.exists(), db.display());
        eprintln!("DIAG db dir: {:?}", std::fs::read_dir(db.parent().unwrap()).map(|d| d.map(|e| e.unwrap().path()).collect::<Vec<_>>()));
        eprintln!("DIAG state dir: {:?}", std::fs::read_dir(&state).map(|d| d.map(|e| e.unwrap().path()).collect::<Vec<_>>()));
        let dump = Command::new("sqlite3").arg("-readonly").arg(state.join(BUILDER_QUEUE_FILENAME)).arg(".dump").output();
        eprintln!("DIAG queue dump: {:?}", dump.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()));
        let out = tree.root.join("sample.txt");
        let ran = Command::new("sample").arg(child.0.id().to_string()).arg("2").arg("-file").arg(&out).output();
        eprintln!("DIAG sample ran: {:?}", ran.map(|o| o.status));
        eprintln!("DIAG sample:\n{}", std::fs::read_to_string(&out).unwrap_or_default());
    }
    assert_eq!(code, Some(3), "rule 9: idle exit");
    assert_eq!(builder_pid_file(&state), None);
}

#[test]
fn rit_closing_the_pipe_makes_run_builder_exit_zero_after_its_running_job() {
    // Hang guard only: stop wakes on the runner's completion, so the job does not race the production grace.
    const EXIT_GRACE_MS: &str = "600000";
    let tree = temp_tree("builder-process-close");
    let (repo, state, gate) = (tree.root.join("repo"), tree.root.join("state"), tree.root.join("release-cold-build"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let mut child = spawn_builder(&state, Some(EXIT_GRACE_MS), &[(COLD_BUILD_GATE, &gate)]);
    let watchdog = kill_after(child.0.id(), CHILD_HANG);
    let mut stdin = child.0.stdin.take().unwrap();
    let mut lines = BufReader::new(child.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|l| l.contains("\"op\":\"ready\"")), "the builder said ready");

    writeln!(stdin, "{}", serde_json::json!({ "id": 1, "op": "ensure", "projectPath": repo })).unwrap();
    let building = lines.by_ref().find(|l| l.contains("\"id\":1")).expect("ensure is answered");
    assert!(building.contains("\"kind\":\"building\""), "{building}");
    assert!(wait_until(|| builder_log(&state).iter().any(|l| l.contains(" job start cold-build "))));
    // The cold build holds the runner, so this window's steps stay queued and their waiter is still waiting when
    // the pipe closes.
    writeln!(stdin, "{}", serde_json::json!({ "id": 2, "op": "runMaintenance" })).unwrap();
    drop(stdin);
    let stopping = lines.by_ref().find(|l| l.contains("\"id\":2")).expect("runMaintenance is answered");
    assert!(stopping.contains("\"ok\":false") && stopping.contains("the index builder is stopping"), "{stopping}");
    assert!(!job_ended_ok(&state, "cold-build", &root), "the build is still held: {:?}", builder_log(&state));
    // That reply exists only once stop has set `stopping` and woken the waiters; stop then parks until the runner
    // is done (builder_service_stop.rs:33-38), which it marks only after the running job ends (run_jobs.rs:46).
    // So the build is let go while shutdown is already waiting on it.
    std::fs::write(&gate, "").unwrap();

    assert_eq!(child.0.wait().unwrap().code(), Some(0));
    drop(watchdog);
    assert!(job_ended_ok(&state, "cold-build", &root), "the running job ended before the exit: {:?}", builder_log(&state));
    assert_eq!(builder_pid_file(&state), None, "builder.pid is removed on the way out");
}

#[test]
fn rit_a_request_still_waiting_when_the_grace_runs_out_exits_zero_and_removes_builder_pid() {
    let tree = temp_tree("builder-process-grace");
    let (big, small, state) = (tree.root.join("big"), tree.root.join("small"), tree.root.join("state"));
    for n in 0..400 {
        write(&big, &format!("src/m{n}.rs"), &format!("pub fn f{n}() {{ g{n}(); }}\npub fn g{n}() {{}}\n"));
    }
    write(&small, "src/a.rs", "pub fn a() {}\n");
    index(&small);
    let mut child = spawn_builder(&state, Some("0"), &[]);
    let mut stdin = child.0.stdin.take().unwrap();
    let mut lines = BufReader::new(child.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|l| l.contains("\"op\":\"ready\"")));
    writeln!(stdin, "{}", serde_json::json!({ "id": 1, "op": "ensure", "projectPath": big })).unwrap();
    assert!(wait_until(|| builder_log(&state).iter().any(|l| l.contains(" job start cold-build "))));
    // The hold of `small` opens with a job queued behind the running cold build, so this ensure is still waiting
    // when the pipe closes and the zero grace is over.
    writeln!(stdin, "{}", serde_json::json!({ "id": 2, "op": "ensure", "projectPath": small })).unwrap();
    drop(stdin);

    assert_eq!(child.0.wait().unwrap().code(), Some(0));
    let big_root = big.to_string_lossy().into_owned();
    assert!(!job_ended_ok(&state, "cold-build", &big_root), "it exited before the job ended: {:?}", builder_log(&state));
    // The fork removes builder.pid on shutdown (main.ts:157-161).
    assert_eq!(builder_pid_file(&state), None, "builder.pid is removed on the way out");
}

#[test]
fn rit_a_real_builder_answers_clean_up_queue_with_zero_removed_and_keeps_its_queue() {
    let tree = temp_tree("builder-process-clean-up");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(client_options(&state, Duration::from_secs(20)));
    let client = guard.client.as_ref().unwrap();
    assert_eq!(client.ensure(&root, None), EnsureOutcome::Ready { root: root.clone() });
    client.caught_up(&root);

    assert_eq!(client.clean_up_queue(), Ok(0));

    // The finished catch-up job's row is not visible through the public `BuilderQueue`; the file and the empty
    // queue a next builder reopens are.
    client.stop();
    // The child can exit while its bounded teardown still holds the queue; the lease is free once released or past
    // the TTL.
    assert!(
        wait_until(|| queue_lease_free(&state)),
        "the builder child released its queue lease: {:?}",
        builder_log(&state)
    );
    assert!(state.join(BUILDER_QUEUE_FILENAME).is_file(), "the queue file stays");
    let reopened = BuilderQueue::open(&state, Arc::new(SystemClock)).unwrap();
    assert_eq!(reopened.state(), QueueState::default(), "no finished job comes back to run");
}

#[test]
#[ignore = "the builder process the builder_process tests start"]
fn rit_builder_child() {
    let Ok(state_dir) = std::env::var(BUILDER_STATE_DIR) else { return };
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
