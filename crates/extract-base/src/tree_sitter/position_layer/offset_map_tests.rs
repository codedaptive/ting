// codechi:test zit
//! Tests that `OffsetMap::new` keeps the chosen encoding.

use crate::tree_sitter::{OffsetMap, ParseEncoding};

#[test]
fn new_retains_the_chosen_encoding() {
    let utf8 = OffsetMap::new("éx", ParseEncoding::Utf8);
    let utf16 = OffsetMap::new("éx", ParseEncoding::Utf16);
    assert_eq!(utf8.utf8_byte(2), 2);
    assert_eq!(utf16.utf8_byte(2), 2);
    assert_eq!(utf8.utf8_byte(1), 1);
    assert_eq!(utf16.utf8_byte(1), 0);
}
