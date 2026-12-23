use super::await_layer_caught_up::await_layer_caught_up;
use std::time::Duration;

#[test]
fn await_layer_caught_up_checks_even_at_the_bound() {
    for (bound, finished, expected) in [
        (Duration::ZERO, true, true),
        (Duration::ZERO, false, false),
        (Duration::from_secs(1), true, true),
    ] {
        assert_eq!(await_layer_caught_up(|| finished, bound), expected, "{bound:?}, {finished}");
    }
}
