// codechi:test zut
use super::error_result::error_result;

#[test]
fn is_the_message_after_error_with_is_error_set() {
    let result = error_result("path must be a string");
    assert!(result.is_error);
    assert_eq!(result.content[0].kind, "text");
    assert_eq!(result.content[0].text, "Error: path must be a string");
}
