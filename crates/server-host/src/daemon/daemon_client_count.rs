//! `Daemon::client_count`.

use super::Daemon;

impl Daemon {
    /// How many socket connections are being served.
    pub fn client_count(&self) -> usize {
        self.host.client_count()
    }
}
