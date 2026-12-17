// codechi:test zit
use super::super::GlobNode;
use super::{defer_glob, GlobParse};

#[test]
fn cargo_glob_deferred_ranges_keep_stable_arena_slots() {
    let input = [97, 98];
    let mut parser = GlobParse::new(&input);
    assert!(matches!(
        defer_glob(&mut parser, 0..2, 0, false, false),
        GlobNode::Reference(0)
    ));
    assert!(matches!(
        defer_glob(&mut parser, 1..2, 1, true, false),
        GlobNode::Reference(1)
    ));
    assert_eq!(parser.requests[1].0, 1..2);
}
