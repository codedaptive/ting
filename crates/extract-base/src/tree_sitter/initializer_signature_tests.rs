// codechi:test zut
use super::initializer_signature;

#[test]
fn utf16_preview_keeps_the_inclusive_hundred_unit_boundary() {
    assert_eq!(initializer_signature("load()"), "= load()");
    assert_eq!(
        initializer_signature(&"x".repeat(100)),
        format!("= {}...", "x".repeat(100))
    );
    assert_eq!(
        initializer_signature(&"😀".repeat(51)),
        format!("= {}...", "😀".repeat(50))
    );
}
