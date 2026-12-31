//! Slot for coordinating process-spawning tests within one test binary: tests/cli, tests/server and tests/validation each
//! include this file and hold their own lock. Only the tests in tests/validation/server's `botlink.rs` and `server_process.rs` run
//! alone so short spawns cannot starve their reply waits; every other test shares the slot. tests/cli and tests/server have no `alone` holder: their tests only share the slot.

use std::sync::RwLock;

static PROCESSES: RwLock<()> = RwLock::new(());

/// Coordinates process-spawning tests within this test binary; each binary that includes this file has its own lock.
/// `alone` holds the write side, excluding all other holders; otherwise tests share the read side.
/// Bind it to a named local as the test's FIRST statement (`let _slot = process_slot(..);`, never `_`)
/// so it drops after the fixtures. Helpers never take it: std's RwLock is not reentrant.
#[must_use]
pub(crate) fn process_slot(alone: bool) -> impl Sized {
    crate::hold_slot::hold_slot(&PROCESSES, alone)
}
