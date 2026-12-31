// codechi:test zut
use super::skip_ws;

#[test]
fn stops_at_the_first_non_space_or_the_end() {
    assert_eq!(skip_ws(b"  a", 0, 3), 2);
    assert_eq!(skip_ws(b"a  ", 1, 3), 3);
    assert_eq!(skip_ws(b"   b", 0, 2), 2, "not past `end`");
}
