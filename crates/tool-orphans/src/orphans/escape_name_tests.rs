// codechi:test zut
//! Tests for escape_name.
use super::escape_name::escape_name;

#[test]
fn escapes_every_dollar_and_leaves_identifier_characters() {
    assert_eq!(escape_name("$cash_é9$$"), r"\$cash_é9\$\$");
}
