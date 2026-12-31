use std::time::Duration;

use super::BuilderTimings;

impl Default for BuilderTimings {
    fn default() -> BuilderTimings {
        BuilderTimings {
            cold_build_deadline: Duration::from_secs(3600),
            catch_up_deadline: Duration::from_secs(1200),
            sync_deadline: Duration::from_secs(600),
            deadline_grace: Duration::from_secs(30),
            open_wait: Duration::from_secs(10),
            recover_wait: Duration::from_secs(10),
            own_retry: Duration::from_secs(1),
            poll: Duration::from_millis(250),
            store_busy_timeout: Duration::from_secs(5),
        }
    }
}
