// codechi:test zit
use super::{repeat_glob, GlobNode, GlobState};

#[test]
fn cargo_glob_nullable_repetition_reaches_a_finite_closure() {
    let state = GlobState {
        position: 0,
        captures: vec![],
    };
    assert_eq!(
        repeat_glob(&GlobNode::Literal(vec![]), 0, false, &[], state.clone()),
        vec![state]
    );
}
