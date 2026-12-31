// codechi:test zut
//! `window_busy_pause`: doubling waits from 1 ms for the first five BUSY failures, then none.

use std::time::Duration;

use crate::database::base::window_busy_pause::window_busy_pause;

#[test]
fn waits_double_for_five_failures_then_give_up() {
    let ms = Duration::from_millis;
    let rows = [
        (0, None),
        (1, Some(ms(1))),
        (2, Some(ms(2))),
        (3, Some(ms(4))),
        (4, Some(ms(8))),
        (5, Some(ms(16))),
        (6, None),
        (u32::MAX, None),
    ];
    for (failures, expected) in rows {
        assert_eq!(window_busy_pause(failures), expected, "failures = {failures}");
    }
}
