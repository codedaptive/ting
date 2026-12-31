// codechi:test zut
//! The last word of a C++ template parameter.

use super::trailing_identifier::trailing_identifier;

#[test]
fn the_last_word() {
    assert_eq!(trailing_identifier("int N"), Some("N"));
    assert_eq!(trailing_identifier("detail::fixed_string S  "), Some("S"));
    assert_eq!(trailing_identifier("typename"), Some("typename"));
    assert_eq!(trailing_identifier("int 3"), None);
    assert_eq!(trailing_identifier(""), None);
}
