// codechi:test zut
use super::is_id_char::is_id_char;

#[test]
fn word_chars_and_dollar_are_identifier_chars() {
    // 4fdda779 callback-synthesizer.ts:2363: `ID_CHAR = /[\w$]/`.
    for b in [b'a', b'Z', b'0', b'_', b'$'] {
        assert!(is_id_char(Some(b)), "{}", char::from(b));
    }
}

#[test]
fn punctuation_space_and_nothing_are_not() {
    for b in [b'-', b' ', b'.', b'{'] {
        assert!(!is_id_char(Some(b)), "{}", char::from(b));
    }
    assert!(!is_id_char(None));
}
