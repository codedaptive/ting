// codechi:test zut
use super::is_identifier::is_identifier;

// `/^[A-Za-z_$][\w$]*$/`, 4fdda779 frameworks/react.ts:664, :1892, :1928.

#[test]
fn whole_text_identifier() {
    assert!(is_identifier("Page"));
    assert!(is_identifier("_$"));
}

#[test]
fn anything_more_is_no_identifier() {
    assert!(!is_identifier("a.b"));
    assert!(!is_identifier("Page "));
    assert!(!is_identifier("9a"));
}

#[test]
fn empty_text_is_no_identifier() {
    assert!(!is_identifier(""));
}
