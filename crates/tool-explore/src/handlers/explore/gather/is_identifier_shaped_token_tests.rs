// codechi:test zut
use super::*;
#[test]
fn prose_is_not_reported_as_a_missing_identifier() {
    assert!(!is_identifier_shaped_token("Explain"));
    assert!(is_identifier_shaped_token("handleEvent"));
    assert!(is_identifier_shaped_token("handle_event"));
    assert!(is_identifier_shaped_token("Foo.run"));
}
