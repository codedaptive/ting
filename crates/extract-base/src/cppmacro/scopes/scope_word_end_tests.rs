// codechi:test zut
use super::scope_word_end;

#[test]
fn reads_dollars_digits_and_non_ascii_units() {
    assert_eq!(scope_word_end(b"a$1\xFF b", 0), Some(4));
    assert_eq!(scope_word_end(b"_x;", 0), Some(2));
    assert_eq!(scope_word_end(b"1a", 0), None);
    assert_eq!(scope_word_end(b"a", 1), None);
}
