// codechi:test zit
use std::sync::atomic::AtomicU64;
use std::time::Duration;

use super::load_timeout::load_timeout;
use super::store_timeout::store_timeout;

fn eight_second_cell() -> AtomicU64 {
    AtomicU64::new(8_000_000_000)
}

#[test]
fn a_stored_ninety_seconds_loads_ninety_seconds() {
    let cell = eight_second_cell();
    store_timeout(&cell, Duration::from_secs(90));
    assert_eq!(load_timeout(&cell), Duration::from_secs(90));
}

#[test]
fn a_stored_zero_loads_zero() {
    let cell = eight_second_cell();
    store_timeout(&cell, Duration::ZERO);
    assert_eq!(load_timeout(&cell), Duration::ZERO);
}

#[test]
fn a_stored_sub_microsecond_bound_loads_to_the_nanosecond() {
    let cell = eight_second_cell();
    store_timeout(&cell, Duration::from_nanos(1_500));
    assert_eq!(load_timeout(&cell), Duration::from_nanos(1_500));
}

#[test]
fn a_stored_bound_past_u64_nanoseconds_saturates() {
    let cell = eight_second_cell();
    store_timeout(&cell, Duration::MAX);
    assert_eq!(load_timeout(&cell), Duration::from_nanos(u64::MAX));
}
