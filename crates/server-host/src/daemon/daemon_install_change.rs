//! `Daemon::install_change`.

use super::Daemon;

impl Daemon {
    /// The install change recorded, if any.
    pub fn install_change(&self) -> Option<String> {
        self.host.install_change()
    }
}
