//! Lua and Luau share require imports and table method receivers.

use super::lua_require_module::lua_require_module;
use super::LuaExtractor;
use extract_base_context::{ExtractorContext, LanguageHooks, NodeExtra};
use crate::positions::WalkSource;
use crate::syntax::is_js_whitespace;
use shared_model::{EdgeKind, NodeKind};
use source_model::utf16_prefix_lossy;
use tree_sitter::Node;

impl LanguageHooks for LuaExtractor {
    /// A `require(...)` call is claimed (true) as an import, so it is not also counted as a call. A
    /// `local x = require("x")` declaration's calls are read here, since the variable branch skips its initializer;
    /// the declaration itself is left to the walk (false).
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        match node.kind() {
            "function_call" => match lua_require_module(node, &ctx.walk_source()) {
                Some(module) => {
                    emit_require(ctx, &module, node);
                    true
                }
                None => false,
            },
            "variable_declaration" => {
                let Some(values) = named_child(node, "assignment_statement").and_then(|a| named_child(a, "expression_list")) else {
                    return false;
                };
                for call in values
                    .named_children(&mut values.walk())
                    .filter(|v| v.kind() == "function_call")
                {
                    if let Some(module) = lua_require_module(call, &ctx.walk_source()) {
                        emit_require(ctx, &module, call);
                    }
                }
                false
            }
            _ => false,
        }
    }

    /// The table a `function t.f()` or `function t:m()` is declared on (`a.b` for `function a.b.c()`), so it extracts as
    /// a method `t::f`; None for a bare `function f()` or `local function f()`.
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let name = node
            .child_by_field_name("name")
            .filter(|n| matches!(n.kind(), "dot_index_expression" | "method_index_expression"))?;
        name.child_by_field_name("table")
            .map(|table| source.node_text(table).to_string())
    }
}

/// An import named `module` at `call` (signature: its trimmed text, the first 100 UTF-16 units, as the fork's
/// `.trim().slice(0, 100)`), and when it was created, an `imports` reference from the current scope at the call.
fn emit_require(ctx: &mut ExtractorContext, module: &str, call: Node) {
    let trimmed = ctx.walk_source().node_text(call).trim_matches(is_js_whitespace);
    let signature = utf16_prefix_lossy(trimmed, 100);
    let extra = NodeExtra {
        signature: Some(signature),
        ..NodeExtra::default()
    };
    if ctx.create_node(NodeKind::Import, module, call, extra).is_some() {
        ctx.add_ref(module.to_string(), EdgeKind::Imports, call);
    }
}

fn named_child<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    node.named_children(&mut node.walk()).find(|c| c.kind() == kind)
}
