// codechi:test zit
//! `SearchBudgets::fuzzy_cap`: how many near names the fuzzy fallback looks up without field filters,
//! `candidates.slice(0, Math.max(L * 2, 50))` (queries.ts:2020-2021). usize::MAX means every name.

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

#[test]
fn a_count_keeps_todays_max_of_n_times_2_and_50() {
    for (n, expected) in [(0, 50), (2, 50), (30, 60)] {
        let budgets = SearchBudgets::of(SearchLimit::Count(n), false);
        assert_eq!(budgets.fuzzy_cap(), expected, "Count({n})");
    }
}

#[test]
fn a_js_limit_is_the_slice_end() {
    let cases = [
        (0.0, 50),
        (2.0, 50),
        (30.0, 60),
        (-1.0, 50),
        (-30.0, 50),
        (2.5, 50),
        // slice(0, 61) after max(61, 50).
        (30.5, 61),
        // slice(0, NaN) is empty.
        (f64::NAN, 0),
        (f64::INFINITY, usize::MAX),
        // max(-Infinity, 50) is 50.
        (f64::NEG_INFINITY, 50),
    ];
    for (limit, expected) in cases {
        let budgets = SearchBudgets::of(SearchLimit::Js(limit), false);
        assert_eq!(budgets.fuzzy_cap(), expected, "L = {limit}");
    }
}
