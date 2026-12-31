// codechi:test zut
use super::skip_go_blanks;

#[test]
fn spaces_and_tabs_are_skipped_up_to_the_next_byte() {
    assert_eq!(skip_go_blanks(b"var \t x", 3), 6);
    assert_eq!(skip_go_blanks(b"var x", 3), 4);
}

#[test]
fn a_non_blank_byte_stays_put() {
    assert_eq!(skip_go_blanks(b"func(", 4), 4);
    assert_eq!(skip_go_blanks(b"x \ny", 1), 2);
}

#[test]
fn trailing_blanks_end_at_the_text_length() {
    assert_eq!(skip_go_blanks(b"x  ", 1), 3);
    assert_eq!(skip_go_blanks(b"", 0), 0);
}
