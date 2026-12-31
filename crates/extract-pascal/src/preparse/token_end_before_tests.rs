// codechi:test zut
use super::token_end_before::token_end_before;

fn before(s: &str, i: usize) -> usize {
    token_end_before(&s.encode_utf16().collect::<Vec<u16>>(), i)
}

#[test]
fn token_end_before_skips_whitespace_and_comments_backwards() {
    // "A: {x} (*y*) record": the token before index 13 ends after the `:` at 1.
    assert_eq!(before("A: {x} (*y*) record", 13), 2);
}

#[test]
fn token_end_before_keeps_an_unopened_close() {
    assert_eq!(before("a} ", 3), 2);
    assert_eq!(before("a*) ", 4), 3);
}

#[test]
fn token_end_before_finds_an_opener_at_index_zero() {
    // `}` at 1 searches back from 0 (JavaScript's -1 clamps to 0) and finds the `{` at 0.
    assert_eq!(before("{} x", 3), 0);
}

#[test]
fn token_end_before_at_the_start_is_zero() {
    assert_eq!(before("   x", 3), 0);
}
