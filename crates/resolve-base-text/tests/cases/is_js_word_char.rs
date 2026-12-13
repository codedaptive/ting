use resolve_base_text::is_js_word_char;

#[test]
fn the_word_class_is_ascii_only() {
    for c in ['é', 'ß', 'π', 'Ж', '中', '٣', '²', 'Ａ'] {
        assert!(!is_js_word_char(c), "expected {c:?} to be rejected");
    }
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
