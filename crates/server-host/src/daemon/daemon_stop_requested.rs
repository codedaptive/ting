use super::Daemon;
use std::sync::atomic::Ordering;

impl Daemon {
    pub fn stop_requested(&self) -> bool {
        self.host
            .handler
            .stop_requested
            .as_ref()
            .is_some_and(|stop| stop.load(Ordering::SeqCst))
    }
}
