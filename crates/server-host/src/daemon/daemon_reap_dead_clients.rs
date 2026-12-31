use super::Daemon;

impl Daemon {
    pub fn reap_dead_clients(&self, is_alive: &dyn Fn(u32) -> bool) -> usize {
        self.host.reap_dead_clients(is_alive)
    }
}
