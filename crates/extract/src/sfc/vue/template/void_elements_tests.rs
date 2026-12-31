// codechi:test zut
use super::VOID_ELEMENTS;

#[test]
fn lists_lowercase_void_elements() {
    assert!(VOID_ELEMENTS.contains(&"input") && VOID_ELEMENTS.contains(&"br"));
    assert!(VOID_ELEMENTS.iter().all(|e| e.bytes().all(|b| b.is_ascii_lowercase())));
}
