//! The natural-exit/group-observation hang guard is a fixture-only 60 s, not the production stop budget or `ps` cap.
//! The collection cases use a real, short-lived, creation-owned child with piped output, and scripted probes and
//! clocks for the unknown and late answers, without elapsed-time assertions. The collector still polls real children
//! with sleeps and a physical deadline, and each case releases its own fixture. The off-lock cases park a lookup on a
//! release file to prove the busy mark refuses the same root while other roots proceed, and restore the owned child
//! on an error or a caught panic; channel receives and busy-mark polling use fixture hang guards.
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use crate::cleanup::{
    clean_command, guard_audit, guard_env, guard_force_stop, guard_observation_script,
    guard_output, guard_probe_restore, guard_registry, guard_spawn, guard_teardown,
    spawn_detached, GuardEvent, GuardObservationClock, GuardObservationProbe,
    GuardObservationStep, GuardProbeFact, GuardProbeProof,
};
use crate::test_dir::TestDir;

use super::{guard_output_with, natural_collection_allowance};

/// The probe count with the first and last eight answers, so a long kernel loop cannot flood a failure message.
fn bounded(probes: &[GuardProbeFact]) -> String {
    format!(
        "{} probes; first 8 {:?}; last 8 {:?}",
        probes.len(),
        &probes[..probes.len().min(8)],
        &probes[probes.len().saturating_sub(8)..]
    )
}

fn natural_collection_allowance_is_the_fixture_only_sixty_second_hang_guard() {
    assert_eq!(natural_collection_allowance(), Duration::from_secs(60));
}

/// A short child that writes `out` to stdout and `err` to stderr (three bytes each), then exits with 3 by itself.
fn lookup(root: &Path) -> u32 {
    let mut command = clean_command("/bin/sh", &guard_env());
    command
        .args(["-c", "printf out; printf err >&2; exit 3"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    guard_spawn(root, &mut command).expect("the lookup starts with creation ownership")
}

fn step(
    probe: GuardObservationProbe,
    before: GuardObservationClock,
    after: GuardObservationClock,
) -> GuardObservationStep {
    GuardObservationStep {
        probe,
        before,
        after,
    }
}

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// The pending creation handles, the completed proofs and the events the registry holds for this root.
fn fixture_state(path: &Path) -> (usize, Vec<GuardProbeProof>, Vec<GuardEvent>) {
    let fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures
        .get(path)
        .expect("the retained fixture is registered");
    (
        fixture.processes.len(),
        fixture.completed.clone(),
        fixture.events.clone(),
    )
}

fn guard_output_injected_unknown_then_real_esrch_before_deadline_collects_and_defers_delete() {
    // slow: collection and teardown may each wait up to their 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-output-recover");
    let path = root.path.clone();
    let pid = lookup(&path);
    let audit = guard_audit(&path);
    let mut script = guard_observation_script(
        &path,
        vec![
            step(
                GuardObservationProbe::InjectedError(Some(libc::EPERM)),
                GuardObservationClock::BeforeDeadline(ms(200)),
                GuardObservationClock::BeforeDeadline(ms(150)),
            ),
            step(
                GuardObservationProbe::RealKernelUntilAbsent,
                GuardObservationClock::BeforeDeadline(ms(150)),
                GuardObservationClock::BeforeDeadline(ms(100)),
            ),
        ],
    );
    let output = guard_output_with(&path, pid, Some(&mut script))
        .unwrap_or_else(|why| panic!("the lookup was not collected: {why}"));
    let (pending, completed, events) = fixture_state(&path);
    let kept = path.exists();
    assert_eq!(
        script.probes.first().map(|p| p.source),
        Some("fixture injection"),
        "{}",
        bounded(&script.probes)
    );
    assert_eq!(
        script
            .probes
            .iter()
            .filter(|p| p.absent == Ok(true))
            .count(),
        1,
        "the first kernel absence must end the collection: {}",
        bounded(&script.probes)
    );
    assert_eq!(output.stdout, b"out");
    assert_eq!(output.stderr, b"err");
    assert_eq!(output.status.code(), Some(3), "{:?}", output.status);
    assert_eq!(pending, 0, "the exited child is still pending: {events:?}");
    assert_eq!(completed.len(), 1, "{completed:?}");
    let proof = &completed[0];
    assert_eq!(proof.pid, pid);
    assert_eq!(proof.status, output.status);
    assert_eq!(proof.group.source, "libc::kill(-pgid, 0)");
    assert_eq!(proof.group.returned, Some(-1));
    assert_eq!(proof.group.errno, Some(libc::ESRCH));
    assert_eq!(proof.group.absent, Ok(true));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, GuardEvent::Signal(_) | GuardEvent::Deleted(_))),
        "collection signalled or deleted the root: {events:?}"
    );
    assert!(
        kept,
        "collection deleted the root before its owner dropped it"
    );

    let collected = events.len();
    drop(root);
    let audited = audit.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert!(
        audited.starts_with(&events),
        "the audit lost collection events: {audited:?}"
    );
    let later = audited.get(collected..).unwrap_or_default();
    assert!(!path.exists(), "the owner Drop did not delete the root");
    assert!(
        later.iter().any(|e| matches!(e, GuardEvent::Deleted(_))),
        "the owner Drop did not record the deletion: {later:?}"
    );
    assert!(
        later
            .iter()
            .all(|e| matches!(e, GuardEvent::PreDelete(..) | GuardEvent::Deleted(_))),
        "the owner Drop re-probed or signalled the child: {later:?}"
    );
    assert!(
        later.iter().any(|e| matches!(
            e,
            GuardEvent::PreDelete(_, proofs) if proofs.iter().any(|p| p.pid == pid)
        )),
        "the owner Drop did not delete with the retained proof: {later:?}"
    );
}

fn guard_output_persistent_unknown_at_the_deadline_retains_root_and_pending_child() {
    // slow: collection and teardown may each wait up to their 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-output-unknown");
    let path = root.path.clone();
    let pid = lookup(&path);
    let mut script = guard_observation_script(
        &path,
        vec![
            step(
                GuardObservationProbe::InjectedError(Some(libc::EPERM)),
                GuardObservationClock::BeforeDeadline(ms(500)),
                GuardObservationClock::BeforeDeadline(ms(400)),
            ),
            step(
                GuardObservationProbe::InjectedError(Some(libc::EPERM)),
                GuardObservationClock::BeforeDeadline(ms(100)),
                GuardObservationClock::AtDeadline,
            ),
        ],
    );
    let output = guard_output_with(&path, pid, Some(&mut script));
    let (pending, completed, events) = fixture_state(&path);
    let kept = path.exists();
    guard_probe_restore(&path);
    guard_force_stop(&path);
    let why = output.expect_err("an unknown absence at the deadline was collected as output");
    assert!(
        why.contains("UNKNOWN")
            && why.contains("deadline")
            && why.contains("EPERM")
            && why.contains(&pid.to_string()),
        "the expired unknown was not reported with its pid, deadline and last errno: {why}"
    );
    assert!(kept, "an unproved collection released the root: {events:?}");
    assert_eq!(
        (pending, completed.len()),
        (1, 0),
        "the pending child was not kept, or a completed proof appeared: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(
            e,
            GuardEvent::Signal(_) | GuardEvent::Deleted(_) | GuardEvent::ExitProved(_)
        )),
        "an unproved collection signalled, deleted or proved exit: {events:?}"
    );
    assert!(
        !script.exhausted,
        "the scripted deadline did not end it: {:?}",
        script.probes
    );
    assert!(
        script
            .probes
            .iter()
            .all(|p| p.source == "fixture injection" && p.errno == Some(libc::EPERM)),
        "{:?}",
        script.probes
    );
}

fn guard_output_kernel_esrch_at_or_after_the_logical_deadline_never_publishes_output() {
    // slow: collection and teardown may each wait up to their 60 s fixture hang guard on a starved host
    for after in [
        GuardObservationClock::AtDeadline,
        GuardObservationClock::AfterDeadline(ms(10)),
    ] {
        let root = TestDir::new("guard-output-late");
        let path = root.path.clone();
        let pid = lookup(&path);
        let mut script = guard_observation_script(
            &path,
            vec![step(
                GuardObservationProbe::RealKernelUntilAbsent,
                GuardObservationClock::BeforeDeadline(ms(100)),
                after,
            )],
        );
        let output = guard_output_with(&path, pid, Some(&mut script));
        let (pending, completed, events) = fixture_state(&path);
        let kept = path.exists();
        guard_force_stop(&path);
        assert!(
            output.is_err(),
            "{after:?} ESRCH published output: {output:?}"
        );
        assert!(
            script.probes.last().is_some_and(|p| p.absent == Ok(true)),
            "{after:?}: no genuine kernel absence inside the physical bound: {}",
            bounded(&script.probes)
        );
        assert!(kept, "{after:?} ESRCH released the root: {events:?}");
        assert_eq!(
            (pending, completed.len()),
            (1, 0),
            "{after:?} ESRCH moved the pending child to a completed proof: {events:?}"
        );
        assert!(
            !events.iter().any(|e| matches!(
                e,
                GuardEvent::GroupExited(_) | GuardEvent::ExitProved(_) | GuardEvent::Deleted(_)
            )),
            "{after:?} ESRCH proved exit or deleted: {events:?}"
        );
        assert!(!script.exhausted, "{}", bounded(&script.probes));
    }
}

/// How long a registry user may take while a collection is parked off the lock: the 60 s fixture hang guard.
const HANG_GUARD: Duration = Duration::from_secs(60);
/// How long a parked collection may take to finish once released; strictly longer than HANG_GUARD.
const PARK_GUARD: Duration = Duration::from_secs(90);

/// A lookup that waits for `release` to exist or 2,400 sleeps of 50 ms, then writes `out` and `err` and exits
/// with 3, as `lookup` does. The iteration limit lets it exit even if the release file is not created.
fn parked_lookup(root: &Path, release: &Path) -> u32 {
    let mut command = clean_command("/bin/sh", &guard_env());
    command
        .args([
            "-c",
            "i=0; while [ ! -e \"$0\" ] && [ $i -lt 2400 ]; do sleep 0.05; i=$((i+1)); done; \
             printf out; printf err >&2; exit 3",
        ])
        .arg(release)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    guard_spawn(root, &mut command).expect("the parked lookup starts with creation ownership")
}

/// Attempts to create the release file on drop, so a failed assertion can still let the parked lookup exit.
struct Release(PathBuf);

impl Drop for Release {
    fn drop(&mut self) {
        let _ = std::fs::write(&self.0, b"");
    }
}

fn start<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (done, result) = channel();
    thread::spawn(move || {
        let _ = done.send(work());
    });
    result
}

/// Whether the root became marked busy within HANG_GUARD.
fn marked_busy(path: &Path) -> bool {
    let deadline = Instant::now() + HANG_GUARD;
    loop {
        let busy = guard_registry()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(path)
            .is_some_and(|fixture| fixture.in_teardown);
        if busy || Instant::now() >= deadline {
            return busy;
        }
        thread::sleep(Duration::from_millis(5));
    }
}

/// How many pending GuardProcess entries hold `pid`, and the root's busy mark, read under one lock.
fn owned_and_mark(path: &Path, pid: u32) -> (usize, bool) {
    let fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures.get(path).expect("the fixture is registered");
    (
        fixture
            .processes
            .iter()
            .filter(|p| p.child.id() == pid)
            .count(),
        fixture.in_teardown,
    )
}

#[test]
fn guard_output_parks_collection_off_the_lock_and_refuses_the_same_root_meanwhile() {
    // slow: collection, teardown and owner Drop use a 60 s fixture hang guard; channel receives allow 60 or 90 s,
    // and busy-mark polling also uses a 60 s deadline.
    let root = TestDir::new("guard-output-parked");
    let other = TestDir::new("guard-output-other");
    let path = root.path.clone();
    let release = Release(path.join("release"));
    let pid = parked_lookup(&path, &release.0);
    let collecting = path.clone();
    let collected = start(move || guard_output(&collecting, pid));
    assert!(marked_busy(&path), "the collection never marked its root busy");

    let other_path = other.path.clone();
    let other_root = start(move || {
        let pid = spawn_detached(&other_path, &["sleep", "300"], &guard_env());
        (pid, guard_teardown(&other_path, true))
    })
    .recv_timeout(HANG_GUARD);
    let Ok((other_pid, other_report)) = other_root else {
        panic!("another root's spawn and teardown waited behind a parked collection");
    };
    assert!(
        other_report.diagnostic.is_none()
            && other_report.events.contains(&GuardEvent::ExitProved(other_pid)),
        "{other_report:?}"
    );

    let spawning = path.clone();
    let spawned = start(move || {
        let mut command = clean_command("sleep", &guard_env());
        command
            .arg("300")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        guard_spawn(&spawning, &mut command).map_err(|e| e.to_string())
    })
    .recv_timeout(HANG_GUARD);
    assert!(
        matches!(spawned, Ok(Err(_))),
        "a spawn into a root under collection was not refused: {spawned:?}"
    );

    let tearing = path.clone();
    let second = start(move || guard_teardown(&tearing, true))
        .recv_timeout(HANG_GUARD)
        .expect("a teardown of the collecting root waited behind it");
    assert!(
        second
            .diagnostic
            .as_deref()
            .is_some_and(|why| why.contains("teardown in progress")),
        "{second:?}"
    );
    assert!(
        !second.events.iter().any(|e| matches!(e, GuardEvent::Deleted(_))) && path.exists(),
        "a teardown during collection deleted the root: {second:?}"
    );
    assert_eq!(
        owned_and_mark(&path, pid),
        (0, true),
        "a refused teardown changed the entry the collection owns"
    );

    let again = path.clone();
    let refused = start(move || guard_output(&again, pid))
        .recv_timeout(HANG_GUARD)
        .expect("a second collection waited behind the first");
    assert!(
        refused
            .as_ref()
            .is_err_and(|why| why.contains("busy off the lock")),
        "a second collection of a busy root was not refused: {refused:?}"
    );
    assert!(
        matches!(collected.try_recv(), Err(TryRecvError::Empty)),
        "the collection finished before its lookup was released"
    );

    drop(release);
    let output = collected
        .recv_timeout(PARK_GUARD)
        .expect("the released collection never returned")
        .unwrap_or_else(|why| panic!("the released lookup was not collected: {why}"));
    assert_eq!(output.stdout, b"out");
    assert_eq!(output.stderr, b"err");
    assert_eq!(output.status.code(), Some(3), "{:?}", output.status);
    let (_, completed, events) = fixture_state(&path);
    assert!(
        completed.iter().any(|proof| proof.pid == pid),
        "the collected proof is not in completed: {completed:?} {events:?}"
    );
    assert_eq!(
        owned_and_mark(&path, pid),
        (0, false),
        "the collected lookup is still pending, or the mark was not cleared"
    );
}

fn guard_output_error_restores_the_owned_child_before_the_mark_clears() {
    // slow: collection and teardown may each wait up to their 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-output-error-restore");
    let path = root.path.clone();
    let pid = lookup(&path);
    let mut script = guard_observation_script(
        &path,
        vec![step(
            GuardObservationProbe::InjectedError(Some(libc::EPERM)),
            GuardObservationClock::BeforeDeadline(ms(100)),
            GuardObservationClock::AtDeadline,
        )],
    );
    let output = guard_output_with(&path, pid, Some(&mut script));
    let state = owned_and_mark(&path, pid);
    guard_force_stop(&path);
    assert!(output.is_err(), "an unknown at the deadline was collected: {output:?}");
    assert_eq!(
        state,
        (1, false),
        "the error did not return the owned child, or left the mark set"
    );
}

fn guard_output_panic_restores_the_owned_child_before_the_mark_clears() {
    // slow: collection and teardown may each wait up to their 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-output-panic-restore");
    let path = root.path.clone();
    let pid = lookup(&path);
    // A clock point Duration::MAX before the deadline cannot be represented, so the first deadline read panics.
    let mut script = guard_observation_script(
        &path,
        vec![step(
            GuardObservationProbe::InjectedError(Some(libc::EPERM)),
            GuardObservationClock::BeforeDeadline(Duration::MAX),
            GuardObservationClock::AtDeadline,
        )],
    );
    let output = guard_output_with(&path, pid, Some(&mut script));
    let state = owned_and_mark(&path, pid);
    guard_force_stop(&path);
    assert!(
        output
            .as_ref()
            .is_err_and(|why| why.contains("observation panicked")),
        "the panicking step was not reported as a caught panic: {output:?}"
    );
    assert!(
        script.probes.is_empty(),
        "the step probed before panicking: {:?}",
        script.probes
    );
    assert_eq!(
        state,
        (1, false),
        "the panic did not return the owned child, or left the mark set"
    );
}

case_table! {
    natural_collection_allowance_is_the_fixture_only_sixty_second_hang_guard,
    guard_output_injected_unknown_then_real_esrch_before_deadline_collects_and_defers_delete,
    guard_output_persistent_unknown_at_the_deadline_retains_root_and_pending_child,
    guard_output_kernel_esrch_at_or_after_the_logical_deadline_never_publishes_output,
    guard_output_error_restores_the_owned_child_before_the_mark_clears,
    guard_output_panic_restores_the_owned_child_before_the_mark_clears,
}
