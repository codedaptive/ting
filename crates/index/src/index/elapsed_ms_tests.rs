// codechi:test zut
use std::time::Duration;

use super::elapsed_ms::elapsed_ms;

#[test]
fn keeps_the_fraction_of_a_millisecond() {
    assert_eq!(elapsed_ms(Duration::from_micros(1_500)), 1.5);
    assert_eq!(elapsed_ms(Duration::ZERO), 0.0);
}
