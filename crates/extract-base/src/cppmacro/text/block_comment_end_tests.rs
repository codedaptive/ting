// codechi:test zut
use super::block_comment_end;

#[test]
fn ends_past_the_close_or_at_the_end() {
    assert_eq!(block_comment_end(b"/* a */b", 2), 7);
    assert_eq!(block_comment_end(b"/*/ a", 2), 5);
}
