// codechi:test zut
use super::*;
#[test]
fn every_byte_changes_identity() {
    assert_ne!(file_fingerprint("a\r\n"), file_fingerprint("a\n"));
    assert!(file_fingerprint("😀").starts_with("2:"));
}
