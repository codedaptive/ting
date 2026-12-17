// codechi:test zut
//! Tests of `LOCK_WAIT`.

use super::record_lock_wait::LOCK_WAIT;
use std::time::Duration;

#[test]
fn zut_lock_wait_is_thirty_seconds() {
    assert_eq!(LOCK_WAIT, Duration::from_secs(30));
}
