use super::{lock_ignoring_poison, Daemon};
use std::time::Duration;

const DRAIN_LIMIT: Duration = Duration::from_secs(5);
const CANCEL_GRACE: Duration = Duration::from_secs(1);

impl Daemon {
    pub fn stop(&self) {
        {
            let _idle_exit = lock_ignoring_poison(&self.idle_exit);
            if !self.host.begin_stop() {
                return;
            }
        }
        if let Some(maintenance) = &self.maintenance {
            maintenance.stop();
        }
        if let Some(opener) = &self.housekeeping.opener {
            opener.stop();
        }
        if let Some(timer) = &self.housekeeping.timer {
            timer.stop();
        }
        self.host.drain.stop(DRAIN_LIMIT, CANCEL_GRACE);
        let http = lock_ignoring_poison(&self.http).take();
        if let Some(mut http) = http {
            http.stop();
        }
        self.host.close_clients(CANCEL_GRACE);
        self.engine.stop();
        self.host.finish_stop();
    }
}
