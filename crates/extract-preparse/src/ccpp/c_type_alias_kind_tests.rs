// codechi:test zut
//! Fork c-cpp.ts:594-612 and 3047-3064 at 4fdda779, resolveTypeAliasKind.

use super::c_type_alias_kind::c_type_alias_kind;
use ::shared::NodeKind;

#[test]
fn typedef_body_decides_aggregate_kind() {
    let source = "typedef enum { A } E; typedef struct { int x; } S; typedef union { int x; } U; typedef struct Tag T; typedef int Integer;";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let root = tree.root_node();
    for (index, expected) in [Some(NodeKind::Enum), Some(NodeKind::Struct), Some(NodeKind::Union), None, None].into_iter().enumerate() {
        assert_eq!(c_type_alias_kind(root.named_child(index).unwrap()), expected);
    }
}
