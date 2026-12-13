//! The post-wait seam selects an opted-in, unreaped fixture process by root and creation token, never by PID.
use std::path::Path;

use super::{guard_registry, GuardEvent};

// This narrows the zombie window against the separate Node tool, but does not order the reap ahead of its check.
pub(super) fn guard_reap_entry(root: &Path, token: u64) -> bool {
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let Some(fixture) = fixtures.get_mut(root) else {
        return false;
    };
    // Teardown or collection owns a handle off-lock; do not reap from a marked entry.
    if fixture.in_teardown {
        return false;
    }
    let Some(process) = fixture
        .processes
        .iter_mut()
        .find(|process| process.token == token && process.status.is_none() && process.reap_on_exit)
    else {
        return false;
    };
    let Ok(Some(status)) = process.child.try_wait() else {
        return false;
    };
    process.status = Some(status);
    fixture.events.push(GuardEvent::ChildStatus(process.child.id(), Ok(Some(status))));
    true
}
