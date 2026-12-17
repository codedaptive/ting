// codechi:test zut
use super::class_before::class_before;

fn before(s: &str, i: usize) -> Option<usize> {
    class_before(&s.encode_utf16().collect::<Vec<u16>>(), i)
}

#[test]
fn class_before_finds_the_word_past_whitespace() {
    assert_eq!(before("Class \n property", 8), Some(0));
    assert_eq!(before("; class operator", 8), Some(2));
}

#[test]
fn class_before_needs_a_whole_word_right_before() {
    assert_eq!(before("Subclass property", 9), None);
    assert_eq!(before("class {x} property", 10), None);
    assert_eq!(before("lass x", 5), None);
}
