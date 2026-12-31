// codechi:test zut
use super::housekeeping_interval;
use std::time::Duration;

#[test]
fn zut_blank_or_unset_interval_defaults_to_one_minute() {
    for raw in [None, Some(""), Some("  ")] {
        assert_eq!(housekeeping_interval(raw), Some(Duration::from_secs(60)));
    }
}

#[test]
fn zut_zero_interval_disables_housekeeping() {
    assert_eq!(housekeeping_interval(Some("0")), None);
}

#[test]
fn zut_fractional_milliseconds_are_floored() {
    assert_eq!(housekeeping_interval(Some("1500.9")), Some(Duration::from_millis(1500)));
}

#[test]
fn zut_invalid_or_non_finite_interval_defaults_to_one_minute() {
    for raw in ["-1", "abc", "NaN", "Infinity"] {
        assert_eq!(housekeeping_interval(Some(raw)), Some(Duration::from_secs(60)));
    }
}

#[test]
fn zut_large_interval_is_capped() {
    assert_eq!(housekeeping_interval(Some("999999999999")), Some(Duration::from_millis(2_147_483_647)));
}
