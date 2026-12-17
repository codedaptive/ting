// codechi:test zut
//! `fts5_idf`.

use crate::search::rank::fts5_idf;

#[test]
fn a_rare_phrase_gets_the_log_ratio() {
    assert_eq!(fts5_idf(10, 2), (8.5f64 / 2.5).ln());
    assert_eq!(fts5_idf(1000, 0), (1000.5f64 / 0.5).ln());
}

#[test]
fn a_phrase_in_half_the_rows_or_more_is_clamped() {
    assert_eq!(fts5_idf(10, 5), 1e-6);
    assert_eq!(fts5_idf(10, 9), 1e-6);
    assert_eq!(fts5_idf(1, 1), 1e-6);
}
