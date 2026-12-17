// codechi:test zut
//! `is_word` is JavaScript's ASCII `^\w+$`.

use super::is_word::is_word;

#[test]
fn zut_is_word() {
    let rows: [(&str, bool); 4] = [("", false), ("a_1", true), ("a-b", false), ("é", false)];
    for (s, expected) in rows {
        assert_eq!(is_word(s), expected, "{s:?}");
    }
}
