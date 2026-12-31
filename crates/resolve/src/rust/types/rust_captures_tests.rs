// codechi:test zut
//! Sibling tests of `rust_captures`. Each compiles through the real thread-local `cached_regex` cache. They cover
//! the owned groups of a regex match, the whole match first, an unmatched optional group as empty text. A
//! pattern that does not compile and a text it does not match give none.

use super::rust_captures::rust_captures;

mod integration {
    use super::*;

    #[test]
    fn zit_the_whole_match_comes_first_then_each_group() {
        assert_eq!(
            rust_captures(r"^(\w+)::(\w+)$", "std::fmt"),
            Some(vec!["std::fmt".into(), "std".into(), "fmt".into()])
        );
    }

    /// Enhanced control (unmatched optional group): a group that did not take part is empty text, not absent.
    #[test]
    fn zit_an_unmatched_optional_group_is_empty_text() {
        assert_eq!(
            rust_captures(r"^(a)(b)?c$", "ac"),
            Some(vec!["ac".into(), "a".into(), String::new()])
        );
    }

    #[test]
    fn zit_a_text_the_pattern_does_not_match_gives_none() {
        assert_eq!(rust_captures(r"^x", "y"), None);
    }

    #[test]
    fn zit_a_pattern_that_does_not_compile_gives_none() {
        assert_eq!(rust_captures("(", "anything"), None);
    }

    #[test]
    fn zit_pin_distinct_patterns_and_invalid_pattern_do_not_poison_later_calls() {
        assert_eq!(rust_captures(r"(cat)", "cat dog"), Some(vec!["cat".into(), "cat".into()]));
        assert_eq!(rust_captures(r"(dog)", "cat dog"), Some(vec!["dog".into(), "dog".into()]));
        assert_eq!(rust_captures("(", "cat dog"), None);
        assert_eq!(rust_captures(r"(dog)", "cat dog"), Some(vec!["dog".into(), "dog".into()]));
    }

    #[test]
    fn zit_pin_unicode_words_multiline_anchors_and_escaped_dots_are_preserved() {
        assert_eq!(
            rust_captures(r"(?m)^(\w+)\.(\w+)$", "decoyXname\ncafé.nom\nend"),
            Some(vec!["café.nom".into(), "café".into(), "nom".into()])
        );
    }
}
