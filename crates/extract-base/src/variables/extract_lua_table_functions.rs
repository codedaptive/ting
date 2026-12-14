//! Keyed nested Lua tables extend a lexical receiver without changing sibling scope.

use extract_base_context::Walker as _;
use crate::variables::{extract_lua_function_value, lua_static_field_name};
use ::tree_sitter::Node;
use crate::context::NativeWalker;

pub(crate) fn extract_lua_table_functions(ctx: &mut NativeWalker, table: Node, receiver: &str) {
    stack_guard!();
    for field in table.named_children(&mut table.walk()).filter(|n| n.kind() == "field") {
        let (Some(name), Some(value)) = (field.child_by_field_name("name"), field.child_by_field_name("value")) else {
            continue;
        };
        let name = lua_static_field_name(
            name,
            ctx.walk_source().node_text(field).trim_start().starts_with('['),
            ctx.walk_source(),
        );
        if name.is_empty() {
            continue;
        }
        match value.kind() {
            "function_definition" => extract_lua_function_value(ctx, value, name, Some(receiver), None),
            "table_constructor" => extract_lua_table_functions(ctx, value, &format!("{receiver}.{name}")),
            _ => {}
        }
    }
}
