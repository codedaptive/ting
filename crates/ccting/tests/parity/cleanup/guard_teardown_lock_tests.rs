// codechi:test rit
//! A teardown parked at its observation seam must not hold the registry lock. Other roots spawn, tear down and take
//! ps evidence meanwhile; the parked root refuses a spawn and a second teardown; a panic during observation leaves
//! every handle with the fixture. Each wait is a channel bounded by a hang guard, never an elapsed-time assertion.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::test_dir::TestDir;

use super::{
    clean_command, guard_env, guard_evidence_pid, guard_registry, guard_spawn, guard_teardown,
    spawn_detached, GuardEvent, GuardReport,
};

/// How long a registry user may take while another root's teardown is parked: the 60 s fixture hang guard these
/// tests run around, above Darwin's 20-40 s EPERM window, so another root's teardown that sits in that window is not
/// mistaken for one blocked on the lock.
const HANG_GUARD: Duration = Duration::from_secs(60);
/// How long the parked teardown may take to reach its seam, or a blocked call to finish once it is released. Strictly
/// longer than HANG_GUARD, so the seam cannot release itself while a caller is still waiting out HANG_GUARD.
const PARK_GUARD: Duration = Duration::from_secs(90);
/// Bounds a real /bin/ps child in guard_evidence_pid, allowing time under load and exceeding the production 2 s cap.
/// Below HANG_GUARD and PARK_GUARD, so the test can detect waiting behind the parked teardown; the allowance is
/// charged only after the lock is taken.
const EVIDENCE_ALLOWANCE: Duration = Duration::from_secs(20);

/// A teardown of `root` stopped at its seam: it holds the fixture and waits for `release` before it observes.
struct Parked {
    release: Sender<()>,
    teardown: JoinHandle<GuardReport>,
}

fn set_seam(root: &Path, hook: Box<dyn FnOnce() + Send>) {
    guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(root.to_path_buf())
        .or_default()
        .before_observe = Some(hook);
}

fn park(root: &Path) -> Parked {
    let (observing, seen) = channel();
    let (release, go) = channel::<()>();
    set_seam(
        root,
        Box::new(move || {
            let _ = observing.send(());
            let _ = go.recv_timeout(PARK_GUARD);
        }),
    );
    let path = root.to_path_buf();
    let teardown = thread::spawn(move || guard_teardown(&path, true));
    assert!(
        seen.recv_timeout(PARK_GUARD).is_ok(),
        "the teardown of {} never reached its observation seam",
        root.display()
    );
    Parked { release, teardown }
}

fn finish(parked: Parked) -> GuardReport {
    let _ = parked.release.send(());
    parked.teardown.join().expect("the parked teardown returns a report")
}

fn start<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (done, result) = channel();
    thread::spawn(move || {
        let _ = done.send(work());
    });
    result
}

/// The result `work` gave while `parked` was still parked, the parked teardown's report, and any result `work` gave
/// only after the release.
fn during<T: Send + 'static>(
    parked: Parked,
    work: impl FnOnce() -> T + Send + 'static,
) -> (Option<T>, GuardReport, Option<T>) {
    let result = start(work);
    let early = result.recv_timeout(HANG_GUARD).ok();
    let first = finish(parked);
    let late = match early {
        Some(_) => None,
        None => result.recv_timeout(PARK_GUARD).ok(),
    };
    (early, first, late)
}

fn sleeper(root: &Path) -> u32 {
    spawn_detached(root, &["sleep", "300"], &guard_env())
}

fn proved(report: &GuardReport, pid: u32) -> bool {
    report.diagnostic.is_none() && report.events.contains(&GuardEvent::ExitProved(pid))
}

#[test]
fn teardown_does_not_hold_the_registry_lock_while_observing() {
    // slow: on a starved host, up to the 90 s PARK_GUARD to park, the 60 s HANG_GUARD, then PARK_GUARD to finish
    let r1 = TestDir::new("guard-lock-parked");
    let r2 = TestDir::new("guard-lock-other");
    let first_pid = sleeper(&r1.path);
    let parked = park(&r1.path);
    let other = r2.path.clone();
    let (early, first, late) = during(parked, move || {
        let pid = sleeper(&other);
        (pid, guard_teardown(&other, true))
    });
    assert!(
        early.is_some(),
        "another root's spawn and teardown waited behind a parked teardown: late={late:?}"
    );
    let (pid, report) = early.expect("checked above");
    assert!(proved(&report, pid), "{report:?}");
    assert!(proved(&first, first_pid), "{first:?}");
}

#[test]
fn a_same_root_spawn_during_teardown_is_refused() {
    // slow: on a starved host, up to the 90 s PARK_GUARD to park, the 60 s HANG_GUARD, then PARK_GUARD to finish
    let r1 = TestDir::new("guard-lock-spawn");
    let first_pid = sleeper(&r1.path);
    let parked = park(&r1.path);
    let path = r1.path.clone();
    let (early, first, late) = during(parked, move || {
        let mut command = clean_command("sleep", &guard_env());
        command
            .arg("300")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        guard_spawn(&path, &mut command).map_err(|e| e.to_string())
    });
    let left = guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&r1.path)
        .map_or(0, |fixture| fixture.processes.len());
    assert!(
        matches!(early, Some(Err(_))),
        "a spawn into a root under teardown was not refused: early={early:?} late={late:?}"
    );
    assert!(proved(&first, first_pid), "{first:?}");
    assert_eq!(left, 0, "a refused spawn left a process in the fixture");
}

#[test]
fn a_second_teardown_of_the_same_root_reports_in_progress_and_deletes_nothing() {
    // slow: on a starved host, up to the 90 s PARK_GUARD to park, the 60 s HANG_GUARD, then PARK_GUARD to finish
    let r1 = TestDir::new("guard-lock-second");
    let first_pid = sleeper(&r1.path);
    let parked = park(&r1.path);
    let path = r1.path.clone();
    let (early, first, late) = during(parked, move || {
        let report = guard_teardown(&path, true);
        (report, path.exists())
    });
    let Some((second, kept)) = early else {
        panic!("a second teardown waited behind the first: late={late:?}");
    };
    assert!(
        second
            .diagnostic
            .as_deref()
            .is_some_and(|why| why.contains("teardown in progress")),
        "{second:?}"
    );
    assert!(
        kept && !second.events.iter().any(|e| matches!(e, GuardEvent::Deleted(_))),
        "a second teardown deleted the root under teardown: {second:?}"
    );
    assert!(proved(&first, first_pid), "{first:?}");
}

#[test]
fn a_panic_during_off_lock_observation_returns_every_handle_to_the_fixture() {
    // slow: both teardowns may wait up to the 60 s fixture hang guard on a starved host
    let r1 = TestDir::new("guard-lock-panic");
    let path = r1.path.clone();
    let pid = sleeper(&path);
    set_seam(&path, Box::new(|| panic!("the observation seam panicked")));
    // Whether the panic propagates or becomes a retained report is the boundary's choice; ownership is the contract.
    let _ = catch_unwind(AssertUnwindSafe(|| guard_teardown(&path, true)));
    let owned: Vec<(u32, bool)> = guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&path)
        .map(|fixture| {
            fixture
                .processes
                .iter()
                .map(|process| (process.child.id(), process.status.is_none()))
                .collect()
        })
        .unwrap_or_default();
    let kept = path.exists();
    let later = guard_teardown(&path, true);
    assert_eq!(
        owned,
        vec![(pid, true)],
        "the unwind did not return the pending child"
    );
    assert!(kept, "the unwind released the root");
    assert!(proved(&later, pid), "{later:?}");
}

#[test]
fn guard_evidence_pid_charges_its_deadline_only_after_it_has_the_lock() {
    // slow: on a starved host, ps evidence may take up to the 20 s allowance; parking and finishing are also bounded
    // by PARK_GUARD, and waiting for the evidence by HANG_GUARD.
    let r1 = TestDir::new("guard-lock-evidence-parked");
    let r2 = TestDir::new("guard-lock-evidence");
    let first_pid = sleeper(&r1.path);
    let parked = park(&r1.path);
    let path = r2.path.clone();
    // The seam waits for release up to PARK_GUARD; during waits up to HANG_GUARD before releasing it.
    let (early, first, late) = during(parked, move || {
        guard_evidence_pid(
            &path,
            std::process::id(),
            Instant::now() + EVIDENCE_ALLOWANCE,
        )
    });
    assert!(
        matches!(early, Some(Ok(_))),
        "ps evidence did not succeed while another root was parked: early={early:?} late={late:?}"
    );
    assert!(proved(&first, first_pid), "{first:?}");
}
