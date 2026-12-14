//! Lua assignment targets retain the written table receiver and full nested-table path.

use crate::variables::lua_static_field_name;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

pub(crate) fn lua_assignment_target(node: Node, source: &WalkSource<'_>) -> Option<(String, Option<String>, String)> {
    if node.kind() == "identifier" {
        let name = source.node_text(node).trim();
        return (!name.is_empty()).then(|| (name.to_string(), None, name.to_string()));
    }
    if !matches!(
        node.kind(),
        "dot_index_expression" | "method_index_expression" | "bracket_index_expression"
    ) {
        return None;
    }
    let receiver = source.node_text(node.child_by_field_name("table")?).trim();
    let field = node
        .child_by_field_name("field")
        .or_else(|| node.child_by_field_name("method"))?;
    let name = lua_static_field_name(field, node.kind() == "bracket_index_expression", *source);
    if receiver.is_empty() || name.is_empty() {
        return None;
    }
    Some((name.to_string(), Some(receiver.to_string()), format!("{receiver}.{name}")))
}
