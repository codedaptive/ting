// codechi:test zut
use std::time::Duration;

use super::stop_grace::StopGrace;

#[test]
fn stop_grace_fields_match_the_values_given() {
    let entry = StopGrace { grace: Duration::from_secs(7), teardown_wait: Duration::from_millis(375) };
    assert_eq!(entry.grace, Duration::from_secs(7));
    assert_eq!(entry.teardown_wait, Duration::from_millis(375));
}
