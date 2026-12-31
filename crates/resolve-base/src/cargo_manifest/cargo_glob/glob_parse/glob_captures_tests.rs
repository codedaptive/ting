// codechi:test zit
use super::super::GlobNode;
use super::collect_glob_captures;

#[test]
fn cargo_glob_capture_metadata_uses_source_positions_not_arena_order() {
    let node = GlobNode::Sequence(vec![
        GlobNode::Capture {
            body: Box::new(GlobNode::Literal(vec![])),
            slot: 8,
        },
        GlobNode::Capture {
            body: Box::new(GlobNode::Literal(vec![])),
            slot: 3,
        },
    ]);
    assert_eq!(
        collect_glob_captures(&node)
            .slots
            .into_iter()
            .collect::<Vec<_>>(),
        [3, 8]
    );
}
