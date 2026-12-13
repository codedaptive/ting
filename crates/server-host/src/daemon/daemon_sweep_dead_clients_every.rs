//! `Daemon::sweep_dead_clients_every`.

use super::Daemon;
use std::time::Duration;

impl Daemon {
    /// Reaps dead clients every `every` until the server stops.
    pub fn sweep_dead_clients_every(&self, every: Duration) {
        self.host.sweep_dead_clients_every(every);
    }
}
