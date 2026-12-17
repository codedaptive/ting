// codechi:test zut
//! Fork c-cpp.ts:397-400, 613-618 at 4fdda779, JavaScript String.trim.

use super::js_trimmed::js_trimmed;

#[test]
fn javascript_whitespace_is_trimmed_but_non_whitespace_is_retained() {
    assert_eq!(js_trimmed("\u{feff}\u{a0}  name\n\u{2028}"), "name");
    assert_eq!(js_trimmed("\u{85}name\u{85}"), "\u{85}name\u{85}");
    assert_eq!(js_trimmed(" \t\n"), "");
    assert_eq!(js_trimmed("inner space"), "inner space");
}
