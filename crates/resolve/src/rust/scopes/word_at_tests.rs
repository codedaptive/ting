// codechi:test zut
use super::word_at::word_at;

#[test]
fn a_keyword_is_a_whole_word() {
    let code = b"x where_y where z";
    assert!(!word_at(code, 2, "where"));
    assert!(word_at(code, 10, "where"));
    assert!(!word_at(b"nowhere", 2, "where"));
    assert!(!word_at(b"wh", 0, "where"));
}
