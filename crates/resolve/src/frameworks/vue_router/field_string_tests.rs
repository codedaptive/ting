// codechi:test zut
use super::field_string::field_string;

// Fork vue-router.ts:148,168,177.
#[test]
fn zut_reads_a_leading_string_after_javascript_whitespace() {
    assert_eq!(field_string(" \t'/home'"), Some("/home".into()));
    assert_eq!(field_string(" computed"), None);
}
