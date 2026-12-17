// codechi:test zut
use super::word_start_before::word_start_before;

fn start(s: &str, i: usize) -> Option<usize> {
    word_start_before(&s.encode_utf16().collect::<Vec<u16>>(), i)
}

#[test]
fn word_start_before_finds_the_word_ending_at_the_index() {
    assert_eq!(start("x: Packed", 9), Some(3));
    assert_eq!(start("a, &End", 7), Some(3));
}

#[test]
fn word_start_before_refuses_no_word_and_a_number() {
    assert_eq!(start("a: ", 3), None);
    assert_eq!(start("x 12", 4), None);
    assert_eq!(start("", 0), None);
}
