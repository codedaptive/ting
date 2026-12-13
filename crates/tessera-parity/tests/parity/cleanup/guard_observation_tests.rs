//! Scripted observation regressions. The real teardown boundary uses scripted probe steps and logical deadline points,
//! without elapsed-time assertions. Its polling sleeps and physical deadline still apply to the real children.
//! Each test releases its own retained fixture before it returns.
use std::path::Path;
use std::time::Duration;

use crate::test_dir::TestDir;

use super::super::{
    guard_env, guard_force_stop, guard_observation_script, guard_registry, guard_teardown_with,
    is_alive, spawn_detached, GuardEvent, GuardObservationClock, GuardObservationProbe,
    GuardObservationStep, GuardProbeFact, GuardProbeProof,
};
use super::assert_order;

fn leader(path: &Path) -> u32 {
    spawn_detached(path, &["sleep", "300"], &guard_env())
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

fn signal_count(events: &[GuardEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, GuardEvent::Signal(_)))
        .count()
}

/// The pending creation handles and the completed proofs the registry still holds for this root.
fn pending_and_completed(path: &Path) -> (usize, usize) {
    let fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures
        .get(path)
        .expect("the retained fixture is registered");
    (fixture.processes.len(), fixture.completed.len())
}

fn pre_delete_proofs(events: &[GuardEvent]) -> Option<Vec<GuardProbeProof>> {
    events.iter().find_map(|e| match e {
        GuardEvent::PreDelete(_, proofs) => Some(proofs.clone()),
        _ => None,
    })
}

/// The probe count with the first and last eight answers, so a long kernel loop cannot flood a failure message.
fn bounded(probes: &[GuardProbeFact]) -> String {
    format!(
        "{} probes; first 8 {:?}; last 8 {:?}",
        probes.len(),
        &probes[..probes.len().min(8)],
        &probes[probes.len().saturating_sub(8)..]
    )
}

fn guard_injected_unknown_then_real_esrch_before_deadline_completes() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-script-recover");
    let path = root.path.clone();
    let pid = leader(&path);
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
    let report = guard_teardown_with(&path, true, Some(&mut script));
    let alive = is_alive(pid);
    let removed = !path.exists();
    guard_force_stop(&path);
    assert!(
        report.diagnostic.is_none(),
        "an injected unknown before the deadline retained the fixture: {report:?}"
    );
    assert!(
        !alive && removed,
        "the real kernel absence did not finish teardown: {report:?}"
    );
    assert!(!script.exhausted, "{}", bounded(&script.probes));
    assert!(script.probes.len() >= 2, "{}", bounded(&script.probes));
    assert_eq!(script.probes[0].source, "fixture injection");
    assert_eq!(script.probes[0].errno, Some(libc::EPERM));
    assert!(script.probes[0].absent.is_err(), "{:?}", script.probes[0]);
    assert!(
        script.probes[1..]
            .iter()
            .all(|p| p.source == "libc::kill(-pgid, 0)"),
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
        "the first kernel absence must end the observation: {}",
        bounded(&script.probes)
    );
    assert!(
        script.probes.last().is_some_and(|p| {
            p.returned == Some(-1) && p.errno == Some(libc::ESRCH) && p.absent == Ok(true)
        }),
        "the last kernel answer was not the native ESRCH absence: {}",
        bounded(&script.probes)
    );
    assert_eq!(
        signal_count(&report.events),
        1,
        "a reaped creation identity was signalled again: {report:?}"
    );
    let proofs = pre_delete_proofs(&report.events)
        .unwrap_or_else(|| panic!("no pre-delete proof: {report:?}"));
    assert_eq!(proofs.len(), 1, "{proofs:?}");
    assert_eq!(proofs[0].pid, pid);
    assert_eq!(
        proofs[0].group.source, "libc::kill(-pgid, 0)",
        "the completed proof was taken from an injected answer: {proofs:?}"
    );
    assert_eq!(proofs[0].group.absent, Ok(true));
    assert_order(&report.events, pid);
}

fn guard_permanent_unknown_retains_root_and_pending_ownership_at_deadline() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-script-unknown");
    let path = root.path.clone();
    let pid = leader(&path);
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
    let report = guard_teardown_with(&path, true, Some(&mut script));
    let kept = path.exists();
    let pending = pending_and_completed(&path);
    guard_force_stop(&path);
    let why = report.diagnostic.as_deref().unwrap_or_default();
    assert!(
        why.contains(&path.display().to_string()) && why.contains(&pid.to_string()),
        "the retained diagnostic does not name the fixture and its pid: {why}"
    );
    assert!(
        why.contains("UNKNOWN") && why.contains("deadline") && why.contains("EPERM"),
        "the expired unknown was not reported with its deadline and last errno: {why}"
    );
    assert!(
        kept,
        "an unproved observation released the root: {report:?}"
    );
    assert_eq!(
        pending,
        (1, 0),
        "the pending reaped leader was not kept, or a completed proof appeared: {report:?}"
    );
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::Deleted(_) | GuardEvent::ExitProved(_))),
        "{:?}",
        report.events
    );
    assert_eq!(
        signal_count(&report.events),
        1,
        "a retried unknown signalled again: {report:?}"
    );
    assert!(
        script
            .probes
            .iter()
            .all(|p| p.source == "fixture injection" && p.absent.is_err()),
        "{:?}",
        script.probes
    );
    assert!(
        !script.exhausted,
        "the observation ran out of script before its deadline: {:?}",
        script.probes
    );
}

fn guard_kernel_esrch_at_or_after_deadline_never_completes() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    for after in [
        GuardObservationClock::AtDeadline,
        GuardObservationClock::AfterDeadline(ms(10)),
    ] {
        let root = TestDir::new("guard-script-late");
        let path = root.path.clone();
        leader(&path);
        let mut script = guard_observation_script(
            &path,
            vec![step(
                GuardObservationProbe::RealKernelUntilAbsent,
                GuardObservationClock::BeforeDeadline(ms(100)),
                after,
            )],
        );
        let report = guard_teardown_with(&path, true, Some(&mut script));
        let kept = path.exists();
        let pending = pending_and_completed(&path);
        guard_force_stop(&path);
        assert!(
            script.probes.last().is_some_and(|p| p.absent == Ok(true)),
            "{after:?}: no genuine kernel absence inside the physical bound: {}",
            bounded(&script.probes)
        );
        assert!(
            report
                .diagnostic
                .as_deref()
                .is_some_and(|why| why.contains(&path.display().to_string())),
            "{after:?} ESRCH completed or was not retained with a path diagnostic: {report:?}"
        );
        assert!(kept, "{after:?} ESRCH released the root: {report:?}");
        assert_eq!(
            pending,
            (1, 0),
            "{after:?} ESRCH moved the pending leader to completed proof: {report:?}"
        );
        assert!(
            !report
                .events
                .iter()
                .any(|e| matches!(e, GuardEvent::ExitProved(_) | GuardEvent::Deleted(_))),
            "{after:?}: {:?}",
            report.events
        );
        assert!(!script.exhausted, "{}", bounded(&script.probes));
    }
}

fn guard_one_real_kernel_probe_at_the_deadline_is_retained_whatever_it_answers() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-script-one-shot");
    let path = root.path.clone();
    let pid = leader(&path);
    let mut script = guard_observation_script(
        &path,
        vec![step(
            GuardObservationProbe::RealKernel,
            GuardObservationClock::BeforeDeadline(ms(100)),
            GuardObservationClock::AtDeadline,
        )],
    );
    let report = guard_teardown_with(&path, true, Some(&mut script));
    let kept = path.exists();
    let pending = pending_and_completed(&path);
    guard_force_stop(&path);
    assert_eq!(script.probes.len(), 1, "{}", bounded(&script.probes));
    assert_eq!(script.probes[0].source, "libc::kill(-pgid, 0)");
    assert!(
        report
            .diagnostic
            .as_deref()
            .is_some_and(|why| why.contains(&path.display().to_string())),
        "a read at the deadline completed the observation: {report:?}"
    );
    assert!(kept, "a read at the deadline released the root: {report:?}");
    assert_eq!(
        pending,
        (1, 0),
        "a read at the deadline moved the pending leader to completed proof: {report:?}"
    );
    assert!(
        !report
            .events
            .iter()
            .any(|e| matches!(e, GuardEvent::ExitProved(_) | GuardEvent::Deleted(_))),
        "a read at the deadline proved exit or deleted {pid}: {:?}",
        report.events
    );
}

/// A real 2.5 s stall before the first probe is inside the fixture-only 60 s hang guard; the kernel still proves exit.
fn guard_real_stall_shorter_than_the_hang_guard_still_proves_exit() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    // slow: real 2.5 s stall, the point of the test
    let root = TestDir::new("guard-script-stall");
    let path = root.path.clone();
    let pid = leader(&path);
    let mut script = guard_observation_script(
        &path,
        vec![
            step(
                GuardObservationProbe::RealKernelAfterStall(ms(2500)),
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
    let report = guard_teardown_with(&path, true, Some(&mut script));
    guard_force_stop(&path);
    assert!(
        report.diagnostic.is_none(),
        "a stall inside the hang guard retained the fixture: {report:?}"
    );
    assert!(
        report.events.contains(&GuardEvent::ExitProved(pid)),
        "a stall inside the hang guard left the exit unproved: {report:?}"
    );
}

fn guard_real_stall_past_the_hang_guard_retains_the_fixture() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("guard-script-past-hang-guard");
    let path = root.path.clone();
    let pid = leader(&path);
    super::super::guard_hang_guard_set(&path, Duration::from_secs(1));
    let mut script = guard_observation_script(
        &path,
        vec![step(
            GuardObservationProbe::RealKernelAfterStall(ms(1500)),
            GuardObservationClock::BeforeDeadline(ms(200)),
            GuardObservationClock::BeforeDeadline(ms(100)),
        )],
    );
    let report = guard_teardown_with(&path, true, Some(&mut script));
    let kept = path.exists();
    let pending = pending_and_completed(&path);
    guard_force_stop(&path);
    let why = report.diagnostic.as_deref().unwrap_or_default();
    assert!(
        why.contains("observation deadline reached after a probe by the real clock hard cap under a script"),
        "a stall past the hang guard was not retained by the real clock: {report:?}"
    );
    assert!(
        kept,
        "a stall past the hang guard released the root: {report:?}"
    );
    assert_eq!(pending, (1, 0), "{report:?}");
    assert_eq!(script.probes.len(), 1, "{}", bounded(&script.probes));
    assert_eq!(script.probes[0].source, "libc::kill(-pgid, 0)");
    assert!(!script.exhausted, "{}", bounded(&script.probes));
    assert!(
        !report.events.iter().any(|e| matches!(
            e,
            GuardEvent::ExitProved(_) | GuardEvent::Deleted(_)
        )),
        "a late probe proved exit or deleted {pid}: {:?}",
        report.events
    );
}

case_table! {
    guard_injected_unknown_then_real_esrch_before_deadline_completes,
    guard_permanent_unknown_retains_root_and_pending_ownership_at_deadline,
    guard_kernel_esrch_at_or_after_deadline_never_completes,
    guard_one_real_kernel_probe_at_the_deadline_is_retained_whatever_it_answers,
    guard_real_stall_shorter_than_the_hang_guard_still_proves_exit,
    guard_real_stall_past_the_hang_guard_retains_the_fixture,
}
