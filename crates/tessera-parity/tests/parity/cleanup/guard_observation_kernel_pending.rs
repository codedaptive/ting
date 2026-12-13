//! The pending-kernel transition for `RealKernelUntilAbsent`, which the capture path applies after it pops the step. A
//! kernel absence (ESRCH with a returned -1) moves the step onto `current`, so its `after` point applies. Any other
//! answer, including a synthetic absence without a kernel call, pushes the step back to the front with `current`
//! unset, so the next read is its `before` point.
use super::{GuardObservationController, GuardObservationStep, GuardProbeFact};

pub fn guard_observation_kernel_pending(
    script: &mut GuardObservationController,
    step: GuardObservationStep,
    fact: &GuardProbeFact,
) {
    // `returned` is set only when the syscall ran, so an injected or synthetic absence never ends the step.
    if fact.returned == Some(-1) && fact.absent == Ok(true) {
        script.current = Some(step);
        return;
    }
    script.current = None;
    script.steps.push_front(step);
}

#[cfg(test)]
#[path = "guard_observation_kernel_pending_tests.rs"]
pub(super) mod guard_regressions;
