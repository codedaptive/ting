//! nix.ts:192-241: an attribute binding is a function when its value is a lambda, else a variable.

use super::{
    curried_params_and_body, emit_module_list_imports, format_function_signature, is_returned_attrset_member, js_trimmed,
};
use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::shared_model::NodeKind;
use ::source_model::utf16_prefix_lossy;
use ::tree_sitter::Node;

/// Declines (false) a binding without an attribute path, a name or a value. A lambda value makes a function named
/// by the path, whose final body is walked in its scope; any other value makes a variable whose signature is
/// `= ` and the value's first 100 UTF-16 units (`...` added when the value has 100 or more), then module-list imports, then the value walked.
pub(crate) fn handle_binding(node: Node, ctx: &mut ExtractorContext) -> bool {
    let source = ctx.walk_source();
    let Some(attrpath) = node.child_by_field_name("attrpath").or_else(|| node.named_child(0)) else {
        return false;
    };
    let name = js_trimmed(source.node_text(attrpath));
    if name.is_empty() {
        return false;
    }
    let Some(value) =
        node.child_by_field_name("expression").or_else(|| node.child_by_field_name("value")).or_else(|| node.named_child(1))
    else {
        return false;
    };
    let is_exported = Some(is_returned_attrset_member(node));
    if value.kind() == "function_expression" {
        let (params, body) = curried_params_and_body(value, &source);
        let signature = Some(format_function_signature(&params));
        let extra = NodeExtra { signature, is_exported, ..NodeExtra::default() };
        if let Some(index) = ctx.create_node(NodeKind::Function, name, node, extra) {
            ctx.push_scope(ctx.result.nodes[index].id.clone());
            if let Some(body) = body {
                ctx.visit_from_hook(body);
            }
            ctx.pop_scope();
        }
        return true;
    }
    let text = source.node_text(value);
    let init = utf16_prefix_lossy(text, 100);
    let cut = if text.encode_utf16().count() >= 100 { "..." } else { "" };
    let signature = (!init.is_empty()).then(|| format!("= {init}{cut}"));
    let extra = NodeExtra { signature, is_exported, ..NodeExtra::default() };
    ctx.create_node(NodeKind::Variable, name, node, extra);
    emit_module_list_imports(ctx, name, value);
    ctx.visit_from_hook(value);
    true
}
