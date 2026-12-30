//! Whether the supplied observation deadline has been reached, and by which clock. Without a script this is the real
//! clock. A script's logical clock can end an observation early but never extend it: the real deadline stays the hard
//! cap, so a script whose leader is never reaped still fails closed. A script that has run out reads as the deadline.
use std::time::Instant;

use super::{GuardObservationClock, GuardObservationController};

pub fn guard_observation_expired(
    script: Option<&mut GuardObservationController>,
    deadline: Instant,
) -> Option<&'static str> {
    let Some(script) = script else {
        return (Instant::now() >= deadline).then_some("real clock");
    };
    // The first read after a probe that consumed its step is that step's `after` point; any other read is the front
    // step's `before` point, which for a pending `RealKernelUntilAbsent` step is that same step.
    let point = match (script.current.take(), script.steps.front()) {
        (Some(step), _) => step.after,
        (None, Some(step)) => step.before,
        (None, None) => {
            script.exhausted = true;
            GuardObservationClock::AtDeadline
        }
    };
    if point.at(deadline) >= deadline {
        return Some(if script.exhausted {
            "scripted clock (script exhausted)"
        } else {
            "scripted clock"
        });
    }
    (Instant::now() >= deadline).then_some("real clock hard cap under a script")
}
