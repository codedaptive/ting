// codechi:test zut
use super::GlobNode;

#[test]
fn cargo_glob_literal_nodes_preserve_utf16_pairs() {
    let node = GlobNode::Literal("🙂".encode_utf16().collect());
    assert!(matches!(node.clone(), GlobNode::Literal(text) if text.len() == 2));
}
