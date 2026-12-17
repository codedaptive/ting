// codechi:test zut
use super::js_trim::js_trim;

// `String.prototype.trim`, which the fork calls throughout (4fdda779 frameworks/react.ts:648, :767, :1650).

#[test]
fn trims_blanks_and_byte_order_marks() {
    assert_eq!(js_trim("\u{feff} a b \t\u{feff}"), "a b");
}

#[test]
fn keeps_next_line() {
    assert_eq!(js_trim("\u{85}a"), "\u{85}a");
}

#[test]
fn all_blank_is_empty() {
    assert_eq!(js_trim(" \n "), "");
}
