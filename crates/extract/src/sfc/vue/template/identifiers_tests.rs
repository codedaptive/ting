// codechi:test zut
use super::identifiers;

#[test]
fn finds_each_identifier_in_order() {
    assert_eq!(identifiers(b"(item, i)"), ["item", "i"]);
    assert_eq!(identifiers(b"{ row, toggle: t }"), ["row", "toggle", "t"]);
    assert_eq!(identifiers(b"9x $a1 _"), ["x", "$a1", "_"]);
    assert!(identifiers(b"1 + 2").is_empty());
}
