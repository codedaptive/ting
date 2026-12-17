// codechi:test zut
//! A byte of the source, NUL past the end.

use super::byte_at::byte_at;

#[test]
fn inside_and_past_the_end() {
    assert_eq!(byte_at(b"ab", 1), b'b');
    assert_eq!(byte_at(b"ab", 2), 0);
    assert_eq!(byte_at(b"", 0), 0);
}
