// codechi:test rit
use super::js_regex::js_regex;

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u1_translations_repeat_without_pattern_crosstalk() {
        for _ in 0..2 {
            let card = js_regex(r"\bCard\b\s+\w+").unwrap();
            let panel = js_regex(r"\bPanel\b\s+\w+").unwrap();
            assert!(card.is_match("éCard\nitem"));
            assert!(!card.is_match("Cardinal item; Panel item"));
            assert!(panel.is_match("Cardinal item; Panel item"));
            assert!(!panel.is_match("éCard\nitem"));
        }
    }

    #[test]
    fn zit_regex_once_u1_invalid_pattern_remains_an_error() {
        assert!(js_regex("(").is_err());
        assert!(js_regex("(").is_err());
    }

    // The fork's patterns run in JavaScript (4fdda779 frameworks/react.ts, e.g. :630, :1650): `\s` holds U+FEFF and not
    // U+0085, `\w` and `\b` are ASCII.

    #[test]
    fn zit_space_class_is_javascripts() {
        let space = js_regex(r"^\s+$").unwrap();
        assert!(space.is_match("\u{feff} \t"));
        assert!(!space.is_match("\u{85}"));
    }

    #[test]
    fn zit_word_class_is_ascii() {
        let word = js_regex(r"^\w+$").unwrap();
        assert!(word.is_match("a_1"));
        assert!(!word.is_match("\u{e9}"));
    }

    #[test]
    fn zit_word_boundary_is_ascii() {
        // `é` is no word char in JavaScript, so a boundary sits between it and `x`.
        assert!(js_regex(r"\bx\b").unwrap().is_match("\u{e9}x"));
    }
}
