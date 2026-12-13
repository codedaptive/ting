//! `Drop for RunScope`.

use crate::current_run::RUN;
use crate::run_scope::RunScope;

impl Drop for RunScope {
    /// Puts this thread back in the run it was in when the scope was entered.
    fn drop(&mut self) {
        RUN.set(self.previous);
    }
}
