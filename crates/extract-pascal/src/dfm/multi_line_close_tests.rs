// codechi:test rit
//! Each expected value is what `/=\s*\(\s*$/` and `/=\s*<\s*$/` give in JavaScript.

use super::multi_line_close;
use ::source_files::js::js_view;

fn close(line: &str) -> Option<char> {
    multi_line_close(&js_view(&line.encode_utf16().collect::<Vec<u16>>())).map(char::from)
}

#[test]
fn a_string_list_closes_with_a_parenthesis_and_a_collection_with_an_angle() {
    assert_eq!(close("  SQL.Strings = ("), Some(')'));
    assert_eq!(close("  Panels = <"), Some('>'));
    assert_eq!(close("Items=(  \r"), Some(')'));
    assert_eq!(close("Items =\u{feff}<\u{a0}"), Some('>'));
}

#[test]
fn the_opener_must_end_the_line_right_after_an_equals() {
    assert_eq!(close("Items = ('a'"), None);
    assert_eq!(close("Items = <item"), None);
    assert_eq!(close("Items ("), None);
    assert_eq!(close("= x ("), None);
    assert_eq!(close("("), None);
    assert_eq!(close("Caption = 'x'"), None);
}
