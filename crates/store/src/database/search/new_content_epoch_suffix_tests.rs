// codechi:test zut

use super::new_content_epoch_suffix::new_content_epoch_suffix;

#[test]
fn returns_distinct_lowercase_hex_suffixes() {
    let first = new_content_epoch_suffix();
    let second = new_content_epoch_suffix();
    assert_ne!(first, second);
    for suffix in [first, second] {
        assert_eq!(suffix.len(), 16);
        assert!(suffix.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));
    }
}
