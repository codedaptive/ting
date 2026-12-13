//! The background thread that closes idle projects.

use super::OpenProjects;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Longest gap between two passes. A project a call is still using when it falls due is skipped and looked at
/// again a floor later, so the closer never spins on one; the floor shrinks to the timeout itself when that is
/// shorter (a test's).
const FLOOR: Duration = Duration::from_secs(1);

/// Starts the thread that closes `projects`' idle ones when they fall due (`close_idle`). It sleeps until the
/// deadline of the least recently used project not recorded pinned (`next_due`; an hour when every one is),
/// wakes early on any change to the table, and ends once the table is closed (`close_all`); join the handle
/// after that to wait for it.
pub fn spawn_idle_closer(projects: Arc<OpenProjects>) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let floor = projects.idle.map_or(FLOOR, |idle| idle.min(FLOOR));
        let mut table = projects.table.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if table.closed {
                return;
            }
            let wait = match projects.next_due(&table) {
                Some(due) => due.saturating_duration_since(Instant::now()).max(floor),
                None => Duration::from_secs(3600),
            };
            table = match projects.changed.wait_timeout(table, wait) {
                Ok((guard, _)) => guard,
                Err(poisoned) => poisoned.into_inner().0,
            };
            if table.closed {
                return;
            }
            drop(table);
            projects.close_idle(Instant::now());
            table = projects.table.lock().unwrap_or_else(|e| e.into_inner());
        }
    })
}
