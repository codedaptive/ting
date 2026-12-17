// codechi:test zit
use super::{backward_glob_leaf, GlobNode, GlobState};

#[test]
fn cargo_glob_backward_literals_end_at_the_assertion_position() {
    let path = [97, 98];
    let state = GlobState {
        position: 2,
        captures: vec![],
    };
    assert_eq!(
        backward_glob_leaf(&GlobNode::Literal(vec![98]), &path, state.clone())[0].position,
        1
    );
    assert!(backward_glob_leaf(&GlobNode::Literal(vec![97]), &path, state).is_empty());
}
