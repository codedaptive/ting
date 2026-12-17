// codechi:test zut
use super::skip_space::skip_space;

#[test]
fn whitespace_is_skipped_and_the_end_is_the_length() {
    assert_eq!(skip_space(b"a  \n\tb", 1), 5);
    assert_eq!(skip_space(b"ab", 0), 0);
    assert_eq!(skip_space(b"a  ", 1), 3);
    assert_eq!(skip_space(b"a", 4), 4);
}
