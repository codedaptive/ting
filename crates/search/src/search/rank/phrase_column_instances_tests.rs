// codechi:test rit
//! `phrase_column_instances`.

use crate::search::rank::phrase_column_instances;
use ::fts_tokens::fts_tokens;

fn count(columns: &[&str], phrase: &str, prefix: bool) -> Vec<u32> {
    let columns: Vec<_> = columns.iter().map(|c| fts_tokens(c)).collect();
    phrase_column_instances(&columns, &fts_tokens(phrase), prefix)
}

#[test]
fn a_prefix_phrase_matches_tokens_starting_with_it() {
    assert_eq!(
        count(
            &["function:abc", "getUser", "x.getUserName get"],
            "get",
            true
        ),
        [0, 1, 2]
    );
    assert_eq!(count(&["getUser"], "get", false), [0]);
}

#[test]
fn a_multi_token_phrase_needs_adjacent_tokens_in_one_column() {
    // `foo.bar` is the phrase `foo bar*`.
    assert_eq!(
        count(&["foo.barrel", "foo x bar", "foo"], "foo.bar", true),
        [1, 0, 0]
    );
    // Only the last token is a prefix.
    assert_eq!(count(&["food.bar"], "foo.bar", true), [0]);
}

#[test]
fn overlapping_instances_all_count() {
    assert_eq!(count(&["a a a"], "a a", false), [2]);
}

#[test]
fn a_phrase_without_tokens_occurs_nowhere() {
    assert_eq!(count(&["a -> b", "->"], "->", true), [0, 0]);
}
