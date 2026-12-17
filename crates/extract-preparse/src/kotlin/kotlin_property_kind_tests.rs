// codechi:test rit
//! Fork kotlin.ts:92-126 at 4fdda779, kotlinPropertyKind.

use super::kotlin_property_kind::kotlin_property_kind;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};
use ::shared::NodeKind;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_kind_follows_the_enclosing_scope() {
    let source = "val topVal = 1\nvar topVar = 2\nclass K {\n    val inst = 3\n    companion object {\n        val shared = 4\n    }\n    fun f() {\n        val local = 5\n    }\n    init { val inInit = 6 }\n}\nobject O {\n    var count = 0\n}\nval (a, b) = pair()\n";
    let tree = parse_kotlin(source);
    let got: Vec<Option<NodeKind>> = nodes_of_kind(tree.root_node(), "property_declaration")
        .into_iter()
        .map(|p| kotlin_property_kind(p, &WalkSource::utf8(source)))
        .collect();
    let want = [
        Some(NodeKind::Constant),
        Some(NodeKind::Variable),
        Some(NodeKind::Field),
        Some(NodeKind::Constant),
        None,
        None,
        Some(NodeKind::Variable),
        None,
    ];
    assert_eq!(got, want);
}
