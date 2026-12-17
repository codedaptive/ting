// codechi:test zit
//! `SearchBudgets::kept`: how many of `len` rescored results the fork's final cut keeps (queries.ts:1909-1911,
//! `if (results.length > limit) results = results.slice(0, limit)`).

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

fn kept(limit: SearchLimit, len: usize) -> usize {
    SearchBudgets::of(limit, false).kept(len)
}

#[test]
fn a_count_truncates_to_it() {
    assert_eq!(kept(SearchLimit::Count(2), 5), 2);
    assert_eq!(kept(SearchLimit::Count(10), 3), 3);
    assert_eq!(kept(SearchLimit::Count(0), 3), 0);
}

#[test]
fn a_js_limit_cuts_as_slice_does() {
    let cases = [
        // `length > NaN` is false: no cut.
        (f64::NAN, 5, 5),
        // `length > Infinity` is false.
        (f64::INFINITY, 5, 5),
        // slice(0, 2.5) keeps 2.
        (2.5, 5, 2),
        (2.0, 5, 2),
        (0.0, 5, 0),
        // slice(0, -1) and slice(0, -1.5) drop the last (ToIntegerOrInfinity truncates toward zero).
        (-1.0, 5, 4),
        (-1.5, 5, 4),
        // More dropped than held: none.
        (-10.0, 3, 0),
        // slice(0, -Infinity) is empty.
        (f64::NEG_INFINITY, 5, 0),
        // length <= L: untouched.
        (10.0, 3, 3),
        (3.0, 3, 3),
        (3.5, 3, 3),
    ];
    for (limit, len, expected) in cases {
        assert_eq!(kept(SearchLimit::Js(limit), len), expected, "L = {limit}, len {len}");
    }
}
