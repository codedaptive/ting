// codechi:test zit
//! Tests for `node_text`: a node's text, or empty when the content does not hold its range.

use super::node_text::node_text;
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language::Rust;

#[test]
fn node_text_reads_the_span() {
    let tree = xiu_tree("fn f() {}", Rust).expect("parses");
    let rows = [("same content", "fn f() {}", "fn f() {}"), ("shorter content", "fn", "")];
    for (name, content, expected) in rows {
        assert_eq!(node_text(tree.root_node(), content), expected, "{name}");
    }
}
