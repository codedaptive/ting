//! One step of an owned group's observation, inside the supplied observation deadline. The deadline is read
//! before a probe and again after it, so an absence that finishes at or after the deadline cannot prove exit. Only a
//! kernel ESRCH completes. An unreaped leader, a present group, an unknown answer (EPERM, EIO, no errno) or an
//! injected absence stays pending and is observed again while time remains; an unknown is never read as absence.
use std::time::Instant;

use super::{
    guard_observation_expired, guard_observation_kernel_pending, guard_probe_capture, GuardEvent,
    GuardObservationController, GuardObservationProbe, GuardProbeFact, GuardProbeProof,
    GuardProcess,
};

/// Distinct probe answers kept for the diagnostic, which bounds its length; the oldest is dropped past the cap.
/// kill(2) gives few distinct answers for one group (present, ESRCH, EPERM, EINVAL), well under this cap.
const SEEN_HISTORY: usize = 8;

pub fn guard_observation_round(
    process: &GuardProcess,
    injected: Option<Option<i32>>,
    events: &mut Vec<GuardEvent>,
    deadline: Instant,
    mut script: Option<&mut GuardObservationController>,
    seen: &mut Vec<GuardProbeFact>,
) -> Result<Option<GuardProbeProof>, String> {
    if let Some(clock) = guard_observation_expired(script.as_deref_mut(), deadline) {
        return Err(expiry(process, "before a probe", clock, seen));
    }
    let Some(status) = process.status else {
        return Ok(None);
    };
    let pid = process.child.id();
    let fact = capture(script.as_deref_mut(), pid, injected);
    if seen.last() != Some(&fact) {
        events.push(GuardEvent::GroupProbe(fact.clone()));
    }
    // Each answer once, most recent last.
    seen.retain(|earlier| earlier != &fact);
    seen.push(fact.clone());
    if seen.len() > SEEN_HISTORY {
        seen.remove(0);
    }
    if let Some(clock) = guard_observation_expired(script, deadline) {
        return Err(expiry(process, "after a probe", clock, seen));
    }
    // `returned` is set only when the syscall ran: an injected ESRCH classifies as absent but is not kernel evidence.
    if fact.returned != Some(-1) || fact.absent != Ok(true) {
        return Ok(None);
    }
    events.push(GuardEvent::GroupExited(pid));
    events.push(GuardEvent::ExitProved(pid));
    Ok(Some(GuardProbeProof {
        pid,
        expected: process.expected,
        status,
        group: fact,
    }))
}

/// Without a script, the fixture's own probe (the kernel, or its injected errno). A script answers with its next step,
/// records every fact it gave with its source, and fails closed with an unknown answer once it has run out. A
/// `RealKernelUntilAbsent` stays queued until kernel absence; `RealKernelAfterStall` sleeps before one kernel probe.
fn capture(
    script: Option<&mut GuardObservationController>,
    pgid: u32,
    injected: Option<Option<i32>>,
) -> GuardProbeFact {
    let Some(script) = script else {
        return guard_probe_capture(pgid, injected);
    };
    let fact = match script.steps.pop_front() {
        Some(step) => {
            let fact = match step.probe {
                GuardObservationProbe::InjectedError(errno) => {
                    guard_probe_capture(pgid, Some(errno))
                }
                GuardObservationProbe::RealKernelAfterStall(stall) => {
                    std::thread::sleep(stall);
                    guard_probe_capture(pgid, None)
                }
                GuardObservationProbe::RealKernel
                | GuardObservationProbe::RealKernelUntilAbsent => guard_probe_capture(pgid, None),
            };
            match step.probe {
                GuardObservationProbe::RealKernelUntilAbsent => {
                    guard_observation_kernel_pending(script, step, &fact)
                }
                GuardObservationProbe::InjectedError(_)
                | GuardObservationProbe::RealKernel
                | GuardObservationProbe::RealKernelAfterStall(_) => script.current = Some(step),
            }
            fact
        }
        None => {
            script.exhausted = true;
            GuardProbeFact {
                pgid,
                source: "script exhausted",
                returned: None,
                errno: None,
                absent: Err(format!(
                    "observation script exhausted for {}",
                    script.root.display()
                )),
            }
        }
    };
    script.probes.push(fact.clone());
    fact
}

/// The retention reason: where the deadline was read and by which clock, the group's state, the leader's kernel
/// status, and the distinct answers seen.
fn expiry(process: &GuardProcess, phase: &str, clock: &str, seen: &[GuardProbeFact]) -> String {
    let state = match seen.last().map(|fact| (&fact.absent, fact.returned)) {
        None => "group not probed: owned leader not reaped",
        Some((Ok(false), _)) => "group still present",
        Some((Ok(true), Some(_))) => "kernel absence read at or after the deadline",
        Some(_) => "group absence UNKNOWN",
    };
    let answers: Vec<String> = seen.iter().map(describe).collect();
    format!(
        "exit is unproved for owned pid/group {}: observation deadline reached {phase} by the {clock}; {state}; \
         leader status {}; distinct probe answers, last one last: [{}]",
        process.child.id(),
        process
            .status
            .map_or("not reaped".to_string(), |status| status.to_string()),
        answers.join(", ")
    )
}

fn describe(fact: &GuardProbeFact) -> String {
    // kill(2) on a group fails with ESRCH, EPERM or EINVAL; any other value is shown by number.
    let errno = match fact.errno {
        Some(libc::ESRCH) => "ESRCH".to_string(),
        Some(libc::EPERM) => "EPERM".to_string(),
        Some(libc::EINVAL) => "EINVAL".to_string(),
        Some(other) => other.to_string(),
        None => "none".to_string(),
    };
    format!(
        "{{source={} returned={:?} errno={errno}}}",
        fact.source, fact.returned
    )
}
