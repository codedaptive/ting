// codechi:test zut
//! `filtered_page_limit`: how the fork's `readFilteredPage` (queries.ts:1926-1945) reads a JS-number page size:
//! `limit === 0` returns at once (:1934), `page.length === limit` stops the read (:1943), so any other value reads
//! every row.

use super::filtered_page_limit::filtered_page_limit;

#[test]
fn zero_is_no_rows_a_positive_integer_that_many_and_anything_else_every_row() {
    let cases = [
        (0.0, 0),
        (1.0, 1),
        (2.0, 2),
        (5.0, 5),
        (100.0, 100),
        (-1.0, usize::MAX),
        (-5.0, usize::MAX),
        (2.5, usize::MAX),
        (-2.5, usize::MAX),
        (f64::NAN, usize::MAX),
        (f64::INFINITY, usize::MAX),
        (f64::NEG_INFINITY, usize::MAX),
    ];
    for (value, expected) in cases {
        assert_eq!(filtered_page_limit(value), expected, "value {value}");
    }
}
