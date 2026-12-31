// codechi:test zut
use super::apply_edits::apply_edits;

fn apply(s: &str, ranges: &[(usize, usize)], words: &[(usize, usize, &'static str)]) -> String {
    String::from_utf16(&apply_edits(&s.encode_utf16().collect::<Vec<u16>>(), ranges, words)).unwrap()
}

#[test]
fn ranges_blank_to_spaces_keeping_line_breaks() {
    assert_eq!(apply("ab\r\ncd", &[(1, 4)], &[]), "a \r\ncd");
    assert_eq!(apply("abcdef", &[(4, 5), (0, 1)], &[]), " bcd f");
}

#[test]
fn words_are_written_and_padded() {
    assert_eq!(apply("record X", &[], &[(0, 6, "string")]), "string X");
    assert_eq!(apply("{$IFDEF X}a", &[], &[(0, 10, "begin")]), "begin     a");
}

#[test]
fn a_word_longer_than_its_span_is_blanked() {
    assert_eq!(apply("ab c", &[], &[(0, 2, "end;")]), "   c");
}

#[test]
fn overlapping_edits_blank_only_past_the_earlier_end() {
    assert_eq!(apply("abcdefg", &[(0, 5)], &[(2, 4, ";")]), "     fg");
    // At the same start the word goes first, then the range blanks the rest.
    assert_eq!(apply("abcdefg", &[(0, 5)], &[(0, 3, ";")]), ";    fg");
}

#[test]
fn surrogate_pairs_blank_to_two_spaces() {
    // JavaScript blanks each UTF-16 unit: one emoji is two spaces.
    assert_eq!(apply("a😀b", &[(1, 3)], &[]), "a  b");
}

#[test]
fn no_edits_is_the_source() {
    assert_eq!(apply("abc", &[], &[]), "abc");
}
