// codechi:test zit
use super::{indexed_hash_input, MAX_SOURCE_FILE_SIZE_BYTES};

#[test]
fn is_the_content_within_the_limit() {
    assert_eq!(indexed_hash_input(MAX_SOURCE_FILE_SIZE_BYTES, || "body".to_string()), "body");
}

#[test]
fn is_the_stamp_over_the_limit_and_never_reads_the_content() {
    let size = MAX_SOURCE_FILE_SIZE_BYTES + 1;
    let text = indexed_hash_input(size, || panic!("content read for an oversize file"));
    assert_eq!(text, format!("ccting:oversize:{size}"));
}
