// codechi:test zut
use super::*;
#[test]
fn conditions_have_the_pinned_utf16_cap_and_ignore_recovery_keywords() {
    assert!(branch_written_condition("let").is_empty());
    assert_eq!(branch_written_condition(" a\n &&  b "), "a && b");
    let out = branch_written_condition(&"x".repeat(100));
    assert_eq!(out.encode_utf16().count(), 80);
    assert!(out.ends_with('…'));
}
