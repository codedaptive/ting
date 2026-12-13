//! Model facts for the pending-kernel transition: no process, no root and no syscall. Each test calls the helper the way
//! the capture path does, after the step is popped, and reads the queue and the clock. A synthetic fact names the
//! answer; none of these tests proves an exit or releases a fixture, and the far deadline lets only the script's clock
//! end an observation.
use std::path::Path;
use std::time::{Duration, Instant};

use super::super::{
    guard_observation_expired, guard_observation_kernel_pending, guard_observation_script,
    GuardObservationClock, GuardObservationController, GuardObservationProbe, GuardObservationStep,
    GuardProbeFact,
};

fn until_step(before_ms: u64, after: GuardObservationClock) -> GuardObservationStep {
    GuardObservationStep {
        probe: GuardObservationProbe::RealKernelUntilAbsent,
        before: GuardObservationClock::BeforeDeadline(Duration::from_millis(before_ms)),
        after,
    }
}

/// A script whose queue has had its front step popped, as the capture path pops it before the helper runs.
fn popped(steps: Vec<GuardObservationStep>) -> GuardObservationController {
    let mut script = guard_observation_script(Path::new("model-root"), steps);
    script.steps.pop_front();
    script
}

/// A fact the model names directly; no kernel call stands behind it.
fn synthetic(
    returned: Option<i32>,
    errno: Option<i32>,
    absent: Result<bool, String>,
) -> GuardProbeFact {
    GuardProbeFact {
        pgid: 4242,
        source: "synthetic model fact",
        returned,
        errno,
        absent,
    }
}

/// The step is back at the front, unconsumed, with no current clock, so the next read is its `before` point and not
/// its `after` point.
fn assert_kept(script: &mut GuardObservationController, step: GuardObservationStep) {
    let front = script.steps.front().copied();
    assert!(
        front.is_some_and(|f| {
            f.probe == GuardObservationProbe::RealKernelUntilAbsent && f.before == step.before
        }),
        "the pending step did not return to the front: {:?}",
        script.steps
    );
    assert_eq!(script.steps.len(), 1, "{:?}", script.steps);
    assert!(
        script.current.is_none(),
        "a pending answer applied the after point: {:?}",
        script.current
    );
    let far = Instant::now() + Duration::from_secs(60);
    assert_eq!(
        guard_observation_expired(Some(script), far),
        None,
        "the next read used the after point instead of the before point"
    );
}

fn an_unknown_answer_keeps_the_kernel_step_pending_at_its_before_point() {
    let step = until_step(150, GuardObservationClock::AtDeadline);
    let mut script = popped(vec![step]);
    let fact = synthetic(None, Some(libc::EPERM), Err("unknown".to_string()));
    guard_observation_kernel_pending(&mut script, step, &fact);
    assert_kept(&mut script, step);
}

fn a_present_group_keeps_the_kernel_step_pending_at_its_before_point() {
    let step = until_step(150, GuardObservationClock::AtDeadline);
    let mut script = popped(vec![step]);
    let fact = synthetic(Some(0), None, Ok(false));
    guard_observation_kernel_pending(&mut script, step, &fact);
    assert_kept(&mut script, step);
}

fn an_absence_without_a_kernel_call_keeps_the_kernel_step_pending() {
    let step = until_step(150, GuardObservationClock::AtDeadline);
    let mut script = popped(vec![step]);
    let fact = synthetic(None, Some(libc::ESRCH), Ok(true));
    guard_observation_kernel_pending(&mut script, step, &fact);
    assert_kept(&mut script, step);
}

fn a_kernel_absence_consumes_the_step_and_applies_its_after_point() {
    let step = until_step(150, GuardObservationClock::AtDeadline);
    let mut script = popped(vec![step]);
    let fact = synthetic(Some(-1), Some(libc::ESRCH), Ok(true));
    guard_observation_kernel_pending(&mut script, step, &fact);
    assert!(script.steps.is_empty(), "{:?}", script.steps);
    assert_eq!(
        script.current.map(|s| s.after),
        Some(GuardObservationClock::AtDeadline),
        "the absence did not leave its after point current: {:?}",
        script.current
    );
    let far = Instant::now() + Duration::from_secs(60);
    assert_eq!(
        guard_observation_expired(Some(&mut script), far),
        Some("scripted clock"),
        "the absence's after point did not end the observation"
    );
    assert!(!script.exhausted, "{:?}", script.probes);
}

fn a_kernel_absence_leaves_the_later_steps_queued_for_their_own_reads() {
    let first = until_step(150, GuardObservationClock::AtDeadline);
    let second = GuardObservationStep {
        probe: GuardObservationProbe::RealKernel,
        before: GuardObservationClock::BeforeDeadline(Duration::from_millis(100)),
        after: GuardObservationClock::BeforeDeadline(Duration::from_millis(50)),
    };
    let mut script = popped(vec![first, second]);
    let fact = synthetic(Some(-1), Some(libc::ESRCH), Ok(true));
    guard_observation_kernel_pending(&mut script, first, &fact);
    assert!(
        script.steps.front().is_some_and(|s| {
            s.probe == GuardObservationProbe::RealKernel
                && s.before == GuardObservationClock::BeforeDeadline(Duration::from_millis(100))
        }),
        "the later step was consumed with the absence: {:?}",
        script.steps
    );
    let far = Instant::now() + Duration::from_secs(60);
    assert_eq!(
        guard_observation_expired(Some(&mut script), far),
        Some("scripted clock"),
        "the absence's after point was not the first read"
    );
    assert_eq!(
        guard_observation_expired(Some(&mut script), far),
        None,
        "the second read did not use the later step's before point"
    );
}

case_table! {
    an_unknown_answer_keeps_the_kernel_step_pending_at_its_before_point,
    a_present_group_keeps_the_kernel_step_pending_at_its_before_point,
    an_absence_without_a_kernel_call_keeps_the_kernel_step_pending,
    a_kernel_absence_consumes_the_step_and_applies_its_after_point,
    a_kernel_absence_leaves_the_later_steps_queued_for_their_own_reads,
}
