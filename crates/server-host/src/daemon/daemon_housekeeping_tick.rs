use super::Daemon;

impl Daemon {
    pub fn housekeeping_tick(&self) {
        if self.host.is_stopping() {
            return;
        }
        (self.housekeeping.pass)();
    }
}
