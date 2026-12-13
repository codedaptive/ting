//! getReceiverType, fork 4fdda779 languages/lua.ts:95-102.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// The table a `function t.f()` or `function t:m()` is declared on (`a.b` for `function a.b.c()`), so it extracts as
/// a method `t::f`; None for a bare `function f()` or `local function f()`.
pub(crate) fn lua_receiver_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let name = node
        .child_by_field_name("name")
        .filter(|n| matches!(n.kind(), "dot_index_expression" | "method_index_expression"))?;
    name.child_by_field_name("table")
        .map(|table| source.node_text(table).to_string())
}
