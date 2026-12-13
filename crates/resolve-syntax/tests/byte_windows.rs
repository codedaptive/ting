use resolve_syntax::cached_bytes_regex;
use std::sync::Arc;

#[test]
fn invalid_patterns_leave_valid_cached_patterns_available() {
    let first = cached_bytes_regex("^reuse$").unwrap();
    assert!(cached_bytes_regex("(").is_none());
    assert!(cached_bytes_regex("(").is_none());
    assert!(Arc::ptr_eq(&first, &cached_bytes_regex("^reuse$").unwrap()));
}

#[test]
fn byte_classes_accept_a_window_cut_inside_a_character() {
    let regex = cached_bytes_regex(r"<((?-u:[^;=])*)>").unwrap();
    let inner = regex.captures(b"Map<K\xC3,V> x").and_then(|c| c.get(1)).unwrap();
    assert_eq!(inner.as_bytes(), b"K\xC3,V");
    assert!(!regex.is_match(b"Map<K=V>"));
}
