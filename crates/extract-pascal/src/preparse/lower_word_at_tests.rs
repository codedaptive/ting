// codechi:test zut
use super::lower_word_at::lower_word_at;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn lower_word_at_reads_the_word_from_its_start() {
    assert_eq!(lower_word_at(&units("  Var X"), 2), "var");
    assert_eq!(lower_word_at(&units("&Begin;"), 0), "&begin");
}

#[test]
fn lower_word_at_is_empty_without_a_word() {
    assert_eq!(lower_word_at(&units("1abc"), 0), "");
    assert_eq!(lower_word_at(&units(" x"), 0), "");
    assert_eq!(lower_word_at(&units("x"), 1), "");
}
