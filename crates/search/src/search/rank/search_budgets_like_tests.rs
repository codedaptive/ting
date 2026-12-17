// codechi:test zit
//! `SearchBudgets::like`: the LIKE page `L` (queries.ts:2291 without field filters, `readFilteredPage` at :2289
//! with them). usize::MAX means no limit.

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

const ALL: usize = usize::MAX;

fn mismatch() -> Result<usize, String> {
    Err("datatype mismatch".to_string())
}

#[test]
fn a_count_is_the_count_with_or_without_field_filters() {
    for n in [0, 2, 30, usize::MAX] {
        for has_fields in [false, true] {
            let budgets = SearchBudgets::of(SearchLimit::Count(n), has_fields);
            assert_eq!(budgets.like(), Ok(n), "Count({n}), fields {has_fields}");
        }
    }
}

#[test]
fn a_js_limit_without_field_filters_is_read_as_sqlite_reads_it() {
    let cases = [
        (0.0, Ok(0)),
        (2.0, Ok(2)),
        (30.0, Ok(30)),
        (-1.0, Ok(ALL)),
        (-30.0, Ok(ALL)),
        (2.5, mismatch()),
        (30.5, mismatch()),
        (f64::NAN, mismatch()),
        (f64::INFINITY, mismatch()),
        (f64::NEG_INFINITY, mismatch()),
    ];
    for (limit, expected) in cases {
        let budgets = SearchBudgets::of(SearchLimit::Js(limit), false);
        assert_eq!(budgets.like(), expected, "L = {limit}");
    }
}

#[test]
fn a_js_limit_with_field_filters_is_a_filtered_page_and_never_errs() {
    let cases = [
        (0.0, 0),
        (2.0, 2),
        (-1.0, ALL),
        (2.5, ALL),
        (f64::NAN, ALL),
        (f64::INFINITY, ALL),
        (f64::NEG_INFINITY, ALL),
    ];
    for (limit, expected) in cases {
        let budgets = SearchBudgets::of(SearchLimit::Js(limit), true);
        assert_eq!(budgets.like(), Ok(expected), "L = {limit}");
    }
}
