// codechi:test zut
use super::word_end;

#[test]
fn runs_over_ascii_word_units() {
    assert_eq!(word_end(b"abc_9 x", 0), 5);
    assert_eq!(word_end(b"abc", 3), 3);
    assert_eq!(word_end(b" x", 0), 0);
}
