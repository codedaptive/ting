// codechi:test zut
use std::sync::atomic::AtomicU64;
use std::time::Duration;

use super::load_timeout::load_timeout;

fn eight_second_cell() -> AtomicU64 {
    AtomicU64::new(8_000_000_000)
}

#[test]
fn a_fresh_cell_at_the_forks_bound_loads_eight_seconds() {
    assert_eq!(load_timeout(&eight_second_cell()), Duration::from_secs(8));
}
