// codechi:test zut
use super::block_delims::BLOCK_DELIMS;

#[test]
fn pairs_each_opener_with_its_closer() {
    assert_eq!(BLOCK_DELIMS.len(), 6);
    assert_eq!(BLOCK_DELIMS[0], ("/*", "*/"));
    assert!(BLOCK_DELIMS.iter().all(|(open, close)| !open.is_empty() && !close.is_empty()));
}
