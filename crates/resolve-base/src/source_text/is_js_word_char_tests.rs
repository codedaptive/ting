// codechi:test zut
use super::is_js_word_char::is_js_word_char;

#[test]
fn zut_accepts_ascii_word_boundaries_and_dollar() {
    for c in ['a', 'z', 'A', 'Z', '0', '9', '_', '$'] {
        assert!(is_js_word_char(c), "expected {c:?} to be accepted");
    }
}

#[test]
fn zut_rejects_ascii_neighbours_and_controls() {
    for c in ['@', '[', '`', '{', '/', ':', '.', '-', ' ', '#', '\0', '\u{7f}'] {
        assert!(!is_js_word_char(c), "expected {c:?} to be rejected");
    }
}

#[test]
fn zut_rejects_non_ascii_letters_and_digits() {
    for c in ['é', 'ß', 'π', 'Ж', '中', '٣', '²', 'Ａ'] {
        assert!(!is_js_word_char(c), "expected {c:?} to be rejected");
    }
}

#[test]
fn zut_matches_the_complete_ascii_word_character_set() {
    for byte in 0_u8..=127 {
        let c = char::from(byte);
        let expected = ('a'..='z').contains(&c)
            || ('A'..='Z').contains(&c)
            || ('0'..='9').contains(&c)
            || c == '_'
            || c == '$';
        assert_eq!(is_js_word_char(c), expected, "character {c:?}");
    }
}
