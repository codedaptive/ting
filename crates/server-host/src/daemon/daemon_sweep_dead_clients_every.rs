use super::Daemon;
use std::time::Duration;

impl Daemon {
    pub fn sweep_dead_clients_every(&self, every: Duration) {
        self.host.sweep_dead_clients_every(every);
    }
}
