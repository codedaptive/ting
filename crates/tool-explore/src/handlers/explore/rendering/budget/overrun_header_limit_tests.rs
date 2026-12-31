// codechi:test zut
use std::cell::Cell;

use super::overrun_header_limit;

#[test]
fn exact_fit_does_not_trim_or_evaluate_overhead() {
    // Header: 1 unit; body: 1. 1 + 2 + 1 + 4 + 11 = 19.
    let called = Cell::new(false);
    assert_eq!(
        overrun_header_limit("h", "x", 4, 19, || {
            called.set(true);
            100
        }),
        None
    );
    assert!(!called.get());
}

#[test]
fn one_unit_over_budget_returns_overhead_less_fixed_costs() {
    // Header: 1 unit; body: 1. Cost 19 exceeds 18; 100 - (2 + 4 + 11) = 83.
    assert_eq!(overrun_header_limit("h", "x", 4, 18, || 100), Some(83));
}

#[test]
fn insufficient_overhead_saturates_header_limit_at_zero() {
    // Header: 1 unit; body: 1. Cost 19 exceeds 18; overhead 10 is less than 17.
    assert_eq!(overrun_header_limit("h", "x", 4, 18, || 10), Some(0));
}

#[test]
fn generous_budget_needs_no_header_limit() {
    // Header: 1 unit; body: 1. Cost 19 is below the remaining budget of 100.
    assert_eq!(overrun_header_limit("h", "x", 4, 100, || 100), None);
}
