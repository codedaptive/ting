//! An unreaped creation handle authorizes the group signal through unsafe libc FFI.
//! Exit proof requires kernel reaping and an absent group.
use std::time::{Duration, Instant};

use super::{
    guard_observation_round, GuardEvent, GuardObservationController, GuardProbeProof, GuardProcess,
    GuardSignal,
};

pub fn guard_observe(
    process: &mut GuardProcess,
    signal: GuardSignal,
    probe_errno: Option<Option<i32>>,
    events: &mut Vec<GuardEvent>,
    deadline: &mut Option<Instant>,
    guard: Duration,
    mut script: Option<&mut GuardObservationController>,
) -> Result<GuardProbeProof, String> {
    let pid = process.child.id();
    // An unreaped leader retains its PID, pinning the group ID while descendants are signalled.
    // A leader already reaped by the opt-in reaper skips signalling; group absence still needs proof.
    if process.status.is_none() {
        events.push(GuardEvent::Signal(pid));
        let outcome = match signal {
            GuardSignal::Kill => {
                // SAFETY: kill takes only integers; the unreaped creation handle pins the target group ID.
                Some(if unsafe { libc::kill(-(pid as libc::pid_t), libc::SIGKILL) } == 0 {
                    Ok(())
                } else {
                    Err(std::io::Error::last_os_error().raw_os_error().unwrap())
                })
            }
            GuardSignal::ClaimSuccess => None,
        };
        events.push(GuardEvent::SignalOutcome(pid, outcome));
        if matches!(signal, GuardSignal::Kill) {
            // Start the shared observation deadline after the first kill returns; later kills never refresh it.
            // Neither success nor errno proves exit; both proceed to kernel-status and group observation.
            deadline.get_or_insert_with(|| Instant::now() + guard);
        }
    }
    // A reaped leader sends no kill: its local guard must not spend a later group's shared observation budget.
    let deadline = deadline.unwrap_or_else(|| Instant::now() + guard);
    let mut last_status = None;
    let mut seen = Vec::new();
    loop {
        let status = match process.status {
            Some(status) => Ok(Some(status)),
            None => process
                .child
                .try_wait()
                .map_err(|e| format!("cannot reap owned pid {pid}: {e}")),
        };
        if last_status.as_ref() != Some(&status) {
            events.push(GuardEvent::ChildStatus(pid, status.clone()));
            last_status = Some(status.clone());
        }
        process.status = status?;
        // Once reaped, never signal that numeric group again. A reused group can only cause retention, and a
        // group not yet proved absent stays pending: it is only probed again, within this same deadline.
        if let Some(proof) = guard_observation_round(
            process,
            probe_errno,
            events,
            deadline,
            script.as_deref_mut(),
            &mut seen,
        )? {
            return Ok(proof);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
