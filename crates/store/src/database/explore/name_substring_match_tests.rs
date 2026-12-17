// codechi:test zit
//! A substring hit owns the complete stored node and its constant score.
use super::NameSubstringMatch;
use crate::database::test_store::node;
#[test]
fn substring_match_keeps_node_and_score() {
    let node = node("id", "Name", "file.ts", 1);
    let hit = NameSubstringMatch {
        node: node.clone(),
        score: 1.0,
    };
    assert_eq!(hit.clone().node, node);
    assert_eq!(hit.score, 1.0);
}
