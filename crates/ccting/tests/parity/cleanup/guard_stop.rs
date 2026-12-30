//! Validate creation ownership before any signal; observe every owned group before allowing fixture release.
use std::path::Path;
use std::time::{Duration, Instant};

use super::{
    guard_observe, guard_reap_commands, guard_reap_inspections, GuardFixture,
    GuardObservationController, GuardSignal,
};

// Kernel-exit observation is fixture-only: a starved host may delay absence beyond the stop code's budget.
const HANG_GUARD: Duration = Duration::from_secs(60);

pub fn guard_stop(
    root: &Path,
    fixture: &mut GuardFixture,
    mut script: Option<&mut GuardObservationController>,
) -> Result<(), String> {
    if !fixture.unowned.is_empty() {
        return Err(format!(
            "no creation ownership for pid(s) {:?}; no signals sent",
            fixture.unowned
        ));
    }
    for process in &fixture.processes {
        if process.expected != process.child.id() {
            return Err(format!(
                "creation identity mismatch for pid {}; owned Child is {}; no signals sent",
                process.expected,
                process.child.id()
            ));
        }
    }
    // Command and inspection reaping share a 20 s hang guard; only kernel-exit observation gets 60 s.
    // ClaimSuccess sends no kill and keeps its short fixture-wide deadline starting before command reaping.
    let allowance = match fixture.signal {
        // A test override covers one Kill teardown only, so a recovery teardown gets the full 60 s guard.
        GuardSignal::Kill => fixture.hang_guard.take().unwrap_or(HANG_GUARD),
        GuardSignal::ClaimSuccess => Duration::from_millis(100),
    };
    let mut deadline = match fixture.signal {
        GuardSignal::Kill => None,
        GuardSignal::ClaimSuccess => Some(Instant::now() + allowance),
    };
    let reap_deadline = Instant::now() + Duration::from_secs(20);
    guard_reap_inspections(root, fixture, reap_deadline)?;
    guard_reap_commands(&mut fixture.commands, reap_deadline)?;
    fixture.completed.reserve(fixture.processes.len());
    while let Some(process) = fixture.processes.first_mut() {
        let proof = guard_observe(
            process,
            fixture.signal,
            fixture.probe_errno,
            &mut fixture.events,
            &mut deadline,
            allowance,
            script.as_deref_mut(),
        )?;
        // Only unfinished handles participate in future stops; completed numeric identities are never revisited.
        fixture.completed.push(proof);
        fixture.processes.remove(0);
    }
    Ok(())
}
