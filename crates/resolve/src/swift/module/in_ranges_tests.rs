// codechi:test zut
//! Membership in a flattened range table.

use super::in_ranges::in_ranges;

#[test]
fn bounds_are_inclusive() {
    let ranges = [0x41, 0x5a, 0x61, 0x7a];
    assert!(in_ranges(0x41, &ranges) && in_ranges(0x5a, &ranges) && in_ranges(0x61, &ranges));
    assert!(!in_ranges(0x40, &ranges) && !in_ranges(0x5b, &ranges) && !in_ranges(0x7b, &ranges));
    assert!(!in_ranges(0x41, &[]));
}
