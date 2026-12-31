use super::{lock_ignoring_poison, Daemon};

impl Daemon {
    pub fn idle_exit(&self) -> Option<&'static str> {
        *lock_ignoring_poison(&self.idle_exit)
    }
}
