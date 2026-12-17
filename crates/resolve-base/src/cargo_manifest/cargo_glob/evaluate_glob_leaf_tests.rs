// codechi:test zit
use super::{evaluate_glob_leaf, GlobNode, GlobState};

#[test]
fn cargo_glob_consuming_instructions_do_not_cross_literal_slashes() {
    let state = GlobState {
        position: 0,
        captures: vec![],
    };
    let positions: Vec<_> =
        evaluate_glob_leaf(&GlobNode::Star { globstar: false }, &[97, 47, 98], state)
            .into_iter()
            .map(|s| s.position)
            .collect();
    assert_eq!(positions, [0, 1]);
}
