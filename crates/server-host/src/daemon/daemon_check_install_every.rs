//! `Daemon::check_install_every`.

use super::Daemon;
use std::time::Duration;

impl Daemon {
    /// Asks `changed` every `every` whether the install changed (`HostDaemon::check_install_every`).
    pub fn check_install_every(&self, every: Duration, changed: impl Fn() -> Option<String> + Send + 'static) {
        self.host.check_install_every(every, changed);
    }
}
