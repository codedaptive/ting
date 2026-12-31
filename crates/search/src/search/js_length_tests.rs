// codechi:test zut
//! `js_length`.

use crate::search::js_length;

#[test]
fn counts_utf16_code_units_as_javascript_length_does() {
    assert_eq!(js_length(""), 0);
    assert_eq!(js_length("abc"), 3);
    assert_eq!(js_length("é"), 1);
    assert_eq!(js_length("請解釋"), 3);
    // An astral character is two code units in JavaScript.
    assert_eq!(js_length("a😀"), 3);
}
