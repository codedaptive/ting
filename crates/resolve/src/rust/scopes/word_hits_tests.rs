// codechi:test zut
use super::word_hits::word_hits;

#[test]
fn only_whole_words_are_hits() {
    assert_eq!(word_hits(b"fn f() { fnx(); x_fn; fn }", "fn"), [0, 22]);
    assert_eq!(word_hits("é fn".as_bytes(), "fn"), [3]);
    assert!(word_hits(b"f", "fn").is_empty());
}
