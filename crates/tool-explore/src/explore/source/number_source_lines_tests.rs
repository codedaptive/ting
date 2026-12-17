// codechi:test rit
use super::*;
#[test]
fn numbers_preserve_tabs_spaces_crlf_unicode_and_the_final_blank_line() {
    let text = "  one\t😀\r\n\tsecond\r\n";
    assert_eq!(
        number_source_lines(text, 10),
        "10\t  one\t😀\r\n11\t\tsecond\r\n12\t"
    );
    assert_eq!(number_source_lines("", 1), "1\t");
}
