// codechi:test zit
//! `SearchBudgets::fuzzy_stop`: the result count at which the fuzzy fallback stops, `results.length >= L` before
//! each name and after each push (queries.ts:2026, :2048). usize::MAX means never; the filters do not change it.

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

#[test]
fn a_count_stops_at_the_count() {
    for n in [0, 2, 30] {
        for has_fields in [false, true] {
            let budgets = SearchBudgets::of(SearchLimit::Count(n), has_fields);
            assert_eq!(budgets.fuzzy_stop(), n, "Count({n}), fields {has_fields}");
        }
    }
}

#[test]
fn a_js_limit_stops_at_its_ceiling_never_for_nan_or_infinity_and_at_once_when_not_positive() {
    let cases = [
        (0.0, 0),
        (2.0, 2),
        (30.0, 30),
        (-1.0, 0),
        (-30.0, 0),
        (2.5, 3),
        (30.5, 31),
        (f64::NAN, usize::MAX),
        (f64::INFINITY, usize::MAX),
        (f64::NEG_INFINITY, 0),
    ];
    for (limit, expected) in cases {
        for has_fields in [false, true] {
            let budgets = SearchBudgets::of(SearchLimit::Js(limit), has_fields);
            assert_eq!(budgets.fuzzy_stop(), expected, "L = {limit}, fields {has_fields}");
        }
    }
}
