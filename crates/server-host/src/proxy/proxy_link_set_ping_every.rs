use super::{PingClock, ProxyLink};
use std::time::{Duration, Instant};

impl ProxyLink {
    pub fn set_ping_every(&self, every: Duration) {
        let _state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.ping.lock().unwrap_or_else(|e| e.into_inner()).1 = PingClock::new(every, Instant::now());
        self.changed.notify_all();
    }
}
