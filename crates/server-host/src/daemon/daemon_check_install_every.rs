use super::Daemon;
use std::time::Duration;

impl Daemon {
    pub fn check_install_every(
        &self,
        every: Duration,
        changed: impl Fn() -> Option<String> + Send + 'static,
    ) {
        self.host.check_install_every(every, changed);
    }
}
