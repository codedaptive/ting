use super::Daemon;

impl Daemon {
    pub fn client_count(&self) -> usize {
        self.host.client_count()
    }
}
