// codechi:test zit
//! `SearchBudgets::filter_only`: the filter-only page `L * 5` (queries.ts:1815), read by SQLite's `LIMIT ?`
//! (:1973) without field filters and by `readFilteredPage` (:1926-1945) with them. usize::MAX means no limit.

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

const ALL: usize = usize::MAX;

fn mismatch() -> Result<usize, String> {
    Err("datatype mismatch".to_string())
}

#[test]
fn a_count_keeps_todays_n_times_5_with_or_without_field_filters() {
    for n in [0, 2, 30] {
        for has_fields in [false, true] {
            let budgets = SearchBudgets::of(SearchLimit::Count(n), has_fields);
            assert_eq!(budgets.filter_only(), Ok(n * 5), "Count({n}), fields {has_fields}");
        }
    }
}

#[test]
fn a_js_limit_without_field_filters_is_read_as_sqlite_reads_it() {
    let cases = [
        (0.0, Ok(0)),
        (2.0, Ok(10)),
        (30.0, Ok(150)),
        (-1.0, Ok(ALL)),
        (-30.0, Ok(ALL)),
        // 12.5 and 152.5 are not integers.
        (2.5, mismatch()),
        (30.5, mismatch()),
        (f64::NAN, mismatch()),
        (f64::INFINITY, mismatch()),
        (f64::NEG_INFINITY, mismatch()),
    ];
    for (limit, expected) in cases {
        let budgets = SearchBudgets::of(SearchLimit::Js(limit), false);
        assert_eq!(budgets.filter_only(), expected, "L = {limit}");
    }
}

#[test]
fn a_js_limit_with_field_filters_is_a_filtered_page_and_never_errs() {
    // 0 none, a positive integer that many, anything else every row.
    let cases = [
        (0.0, 0),
        (2.0, 10),
        (-1.0, ALL),
        (2.5, ALL),
        (f64::NAN, ALL),
        (f64::INFINITY, ALL),
        (f64::NEG_INFINITY, ALL),
    ];
    for (limit, expected) in cases {
        let budgets = SearchBudgets::of(SearchLimit::Js(limit), true);
        assert_eq!(budgets.filter_only(), Ok(expected), "L = {limit}");
    }
}
