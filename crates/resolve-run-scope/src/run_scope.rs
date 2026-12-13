//! `RunScope`: this thread is in one resolver run while the scope lives.

use crate::current_run::RUN;

/// While it lives, this thread's `current_run` is the run it entered; dropping it restores the
/// run the thread was in before, so scopes nest.
pub struct RunScope {
    pub previous: u64,
}

impl RunScope {
    /// Puts this thread in `run` until the returned scope drops.
    #[must_use = "the thread leaves the run when the scope drops"]
    pub fn enter(run: u64) -> RunScope {
        RunScope {
            previous: RUN.replace(run),
        }
    }
}
