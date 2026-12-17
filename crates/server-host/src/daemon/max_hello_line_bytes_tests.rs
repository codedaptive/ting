// codechi:test zut
use super::MAX_HELLO_LINE_BYTES;

#[test]
fn is_64_kib() {
    assert_eq!(MAX_HELLO_LINE_BYTES, 64 * 1024);
}
