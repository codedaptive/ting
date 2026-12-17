// codechi:test zit
//! `JS_SPACE`: the characters JavaScript's `\s` matches, not Rust's.

use super::js_space::JS_SPACE;
use regex::Regex;

#[test]
fn zut_js_space_takes_bom_and_leaves_next_line() {
    let Ok(blank) = Regex::new(&format!("^{JS_SPACE}+$")) else {
        panic!("JS_SPACE is a valid class");
    };
    assert!(blank.is_match(" \t\r\n\u{0B}\u{0C}\u{A0}\u{FEFF}\u{2028}\u{3000}"));
    assert!(!blank.is_match("\u{85}"));
}
