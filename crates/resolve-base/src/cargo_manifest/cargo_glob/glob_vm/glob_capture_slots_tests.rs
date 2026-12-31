// codechi:test zit
use super::{glob_capture_slots, GlobNode};

#[test]
fn cargo_glob_capture_reset_follows_arena_references() {
    let arena = vec![GlobNode::Capture {
        body: Box::new(GlobNode::Literal(vec![97])),
        slot: 2,
    }];
    assert_eq!(glob_capture_slots(&GlobNode::Reference(0), &arena), [2]);
}
