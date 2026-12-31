// codechi:test zit
use std::time::Duration;

use super::stop_grace::StopGrace;
use super::stop_grace_record::{record_stop_grace, take_stop_graces};

#[test]
fn stop_grace_record_drains_entries_in_insertion_order() {
    take_stop_graces();
    record_stop_grace(Duration::from_secs(7), Duration::from_millis(100));
    record_stop_grace(Duration::ZERO, Duration::from_millis(250));
    assert_eq!(take_stop_graces(), [
        StopGrace { grace: Duration::from_secs(7), teardown_wait: Duration::from_millis(100) },
        StopGrace { grace: Duration::ZERO, teardown_wait: Duration::from_millis(250) },
    ]);
    assert!(take_stop_graces().is_empty());
}
