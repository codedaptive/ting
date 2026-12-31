// codechi:test zit
//! Tests for `unclosed_angle`.

use super::{group_rust_tokens, lex_rust_tokens, unclosed_angle};

fn open_in(source: &str) -> Option<usize> {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    unclosed_angle(source, &tree)
}

#[test]
fn finds_the_innermost_open_angle() {
    assert_eq!(open_in("HashMap<K, Vec<u8>, V"), Some(1));
    assert_eq!(open_in("a < b"), Some(1));
    assert_eq!(open_in("A<B<C"), Some(3));
}

#[test]
fn closed_angles_open_nothing() {
    assert_eq!(open_in("Vec<u8>, x"), None);
    assert_eq!(open_in("Vec<Vec<u8>> x"), None);
    assert_eq!(open_in("a b"), None);
}
