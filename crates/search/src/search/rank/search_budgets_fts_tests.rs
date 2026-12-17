// codechi:test zit
//! `SearchBudgets::fts`: the FTS page `max(L * 5, 100)` (queries.ts:2169), read by SQLite's `LIMIT ?` (:2206)
//! without field filters, where a rejected value is the fork's caught FTS error (:2214; None, FTS is skipped), and
//! by `readFilteredPage` (:2204) with them. usize::MAX means no limit.

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

const ALL: usize = usize::MAX;

#[test]
fn a_count_keeps_todays_max_of_n_times_5_and_100() {
    for (n, expected) in [(0, 100), (2, 100), (30, 150)] {
        for has_fields in [false, true] {
            let budgets = SearchBudgets::of(SearchLimit::Count(n), has_fields);
            assert_eq!(budgets.fts(), Some(expected), "Count({n}), fields {has_fields}");
        }
    }
}

#[test]
fn a_js_limit_without_field_filters_is_none_when_sqlite_would_throw() {
    let cases = [
        (0.0, Some(100)),
        (2.0, Some(100)),
        (30.0, Some(150)),
        (-1.0, Some(100)),
        (-30.0, Some(100)),
        // max(12.5, 100) is an integer; max(152.5, 100) is not.
        (2.5, Some(100)),
        (30.5, None),
        // Math.max(NaN, 100) is NaN.
        (f64::NAN, None),
        (f64::INFINITY, None),
        // Math.max(-Infinity, 100) is 100.
        (f64::NEG_INFINITY, Some(100)),
    ];
    for (limit, expected) in cases {
        let budgets = SearchBudgets::of(SearchLimit::Js(limit), false);
        assert_eq!(budgets.fts(), expected, "L = {limit}");
    }
}

#[test]
fn a_js_limit_with_field_filters_is_a_filtered_page() {
    let cases = [
        (0.0, 100),
        (2.0, 100),
        (-1.0, 100),
        (2.5, 100),
        (f64::NAN, ALL),
        (f64::INFINITY, ALL),
        (f64::NEG_INFINITY, 100),
    ];
    for (limit, expected) in cases {
        let budgets = SearchBudgets::of(SearchLimit::Js(limit), true);
        assert_eq!(budgets.fts(), Some(expected), "L = {limit}");
    }
}
