// codechi:test zut
use super::is_js_regex_word_at::is_js_regex_word_at;

/// JavaScript's `\w`: ASCII letters, digits and `_`; not `$`, a space, a byte past ASCII or past the end.
#[test]
fn zut_is_js_regex_word_at_reads_ascii_words() {
    let source = "a_9$ é".as_bytes();
    for (at, expected) in [(0, true), (1, true), (2, true), (3, false), (4, false), (5, false), (9, false)] {
        assert_eq!(is_js_regex_word_at(source, at), expected, "at {at}");
    }
}
