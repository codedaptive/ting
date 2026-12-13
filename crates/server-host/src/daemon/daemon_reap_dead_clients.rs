//! `Daemon::reap_dead_clients`.

use super::Daemon;

impl Daemon {
    /// Closes the connections whose launcher or host has exited; returns how many.
    pub fn reap_dead_clients(&self, is_alive: &dyn Fn(u32) -> bool) -> usize {
        self.host.reap_dead_clients(is_alive)
    }
}
