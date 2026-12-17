use std::time::Duration;

use super::BuilderTimings;

impl Default for BuilderTimings {
    fn default() -> BuilderTimings {
        BuilderTimings {
            open_wait: Duration::from_secs(10),
            recover_wait: Duration::from_secs(10),
            own_retry: Duration::from_secs(1),
            poll: Duration::from_millis(250),
            hold_idle_timeout: Some(Duration::from_secs(600)),
            store_busy_timeout: Duration::from_secs(5),
        }
    }
}
