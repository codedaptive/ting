// codechi:test zut
//! `fts_phrases`: the phrase list of the fork's `searchNodesFTS` (queries.ts:2150-2158).

use crate::search::query::fts_phrases;

#[test]
fn splits_on_whitespace_and_keeps_each_term() {
    assert_eq!(fts_phrases("auth user"), vec!["auth", "user"]);
    assert_eq!(fts_phrases("  "), Vec::<String>::new());
}

#[test]
fn reads_a_double_colon_as_whitespace() {
    // #173: `stage_apply::run` must not collapse to `stage_applyrun`.
    assert_eq!(fts_phrases("stage_apply::run"), vec!["stage_apply", "run"]);
    // A single colon is stripped without splitting.
    assert_eq!(fts_phrases("a:b"), vec!["ab"]);
}

#[test]
fn strips_fts5_special_characters() {
    assert_eq!(
        fts_phrases("\"get'User\"* (x) ^y"),
        vec!["getUser", "x", "y"]
    );
    // A term made only of special characters vanishes.
    assert_eq!(fts_phrases("foo ** bar"), vec!["foo", "bar"]);
}

#[test]
fn drops_boolean_operators_in_any_case() {
    assert_eq!(
        fts_phrases("a AND b or c Not d near e NEARx"),
        vec!["a", "b", "c", "d", "e", "NEARx"]
    );
}

#[test]
fn keeps_punctuation_only_terms_r4() {
    // R4: the fork keeps `->` and `-` as phrases (`"->"*`, `"-"*`). FTS5's unicode61 reads them as phrases with no
    // tokens, which match nothing and raise no error, so `a - b` still matches `a` or `b` (probed on SQLite 3.54).
    assert_eq!(fts_phrases("->"), vec!["->"]);
    assert_eq!(fts_phrases("a - b"), vec!["a", "-", "b"]);
}
