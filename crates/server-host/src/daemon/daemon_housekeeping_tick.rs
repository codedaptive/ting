//! `Daemon::housekeeping_tick` (fork 4fdda779 engine.ts:213-216).

use super::Daemon;

impl Daemon {
    /// One housekeeping pass now, whatever CCTING_HOUSEKEEPING_INTERVAL_MS says: the same pass the timer runs
    /// (`DaemonHousekeeping::start`), returning once it is done; the opener pass it ends with, with a builder, is
    /// started and not waited for. A no-op once `stop` has begun.
    pub fn housekeeping_tick(&self) {
        if self.host.is_stopping() {
            return;
        }
        (self.housekeeping.pass)();
    }
}
