use super::Daemon;

impl Daemon {
    pub fn install_change(&self) -> Option<String> {
        self.host.install_change()
    }
}
