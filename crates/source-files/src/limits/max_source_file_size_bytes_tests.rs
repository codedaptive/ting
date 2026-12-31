// codechi:test zut
use super::MAX_SOURCE_FILE_SIZE_BYTES;

#[test]
fn is_one_mebibyte() {
    assert_eq!(MAX_SOURCE_FILE_SIZE_BYTES, 1_048_576);
}
