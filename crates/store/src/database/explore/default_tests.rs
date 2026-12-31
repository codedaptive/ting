// codechi:test zit
//! The separate Default method retains the fork's 30-row limit.

use super::NameSubstringOptions;

#[test]
fn substring_default_limit_is_thirty() {
    assert_eq!(NameSubstringOptions::default().limit, 30);
}
