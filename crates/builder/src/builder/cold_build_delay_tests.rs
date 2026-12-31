// codechi:test zut
use std::time::Duration;

use super::cold_build_delay::cold_build_delay;

#[test]
fn an_unset_delay_does_not_wait() {
    assert_eq!(cold_build_delay(None), None);
}

#[test]
fn empty_or_whitespace_delay_does_not_wait() {
    for raw in ["", "   "] {
        assert_eq!(cold_build_delay(Some(raw)), None, "{raw:?}");
    }
}

#[test]
fn invalid_or_nonfinite_delay_does_not_wait() {
    for raw in ["abc", "NaN", "inf", "Infinity"] {
        assert_eq!(cold_build_delay(Some(raw)), None, "{raw:?}");
    }
}

#[test]
fn nonpositive_delay_does_not_wait() {
    for raw in ["0", "-5"] {
        assert_eq!(cold_build_delay(Some(raw)), None, "{raw:?}");
    }
}

#[test]
fn positive_number_formats_are_read_as_milliseconds() {
    for (raw, expected) in [
        ("1500", 1500),
        (" 1500 ", 1500),
        ("1e3", 1000),
        ("0x10", 16),
    ] {
        assert_eq!(cold_build_delay(Some(raw)), Some(Duration::from_millis(expected)), "{raw:?}");
    }
}

#[test]
fn javascript_prefixed_integer_formats_are_read_as_milliseconds() {
    for (raw, expected) in [("0o17", 15), ("0O17", 15), ("0b101", 5), ("0B101", 5), ("0X1f", 31)] {
        assert_eq!(cold_build_delay(Some(raw)), Some(Duration::from_millis(expected)), "{raw:?}");
    }
}

#[test]
fn positive_fractions_are_truncated_and_below_one_is_one_millisecond() {
    for (raw, expected) in [("1.5", 1), ("0.5", 1), ("1500.9", 1500)] {
        assert_eq!(cold_build_delay(Some(raw)), Some(Duration::from_millis(expected)), "{raw:?}");
    }
}

#[test]
fn node_timeout_max_is_kept_but_larger_delays_become_one_millisecond() {
    assert_eq!(cold_build_delay(Some("2147483647")), Some(Duration::from_millis(2147483647)));
    assert_eq!(cold_build_delay(Some("3000000000")), Some(Duration::from_millis(1)));
}
