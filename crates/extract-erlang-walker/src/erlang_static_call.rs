//! Remote qualifiers can wrap the call or be its expression; dynamic qualifiers never fall back to a bare name.

use super::{atom_text, erlang_mfa_call, erlang_server_call, named_arg_count, ErlangState};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn erlang_static_call(node: Node, ctx: &mut ExtractorContext, state: &ErlangState) {
    let mut callee = node.child_by_field_name("expr");
    let module_wrapper = if let Some(parent) = node.parent().filter(|n| n.kind() == "remote") {
        parent.child_by_field_name("module")
    } else if let Some(remote) = callee.filter(|n| n.kind() == "remote") {
        callee = remote.child_by_field_name("fun");
        remote.child_by_field_name("module")
    } else {
        None
    };
    let Some(callee) = callee.filter(|n| n.kind() == "atom") else {
        return;
    };
    let module_expr = module_wrapper.and_then(|n| n.child_by_field_name("module"));
    let module = match module_expr {
        Some(module) if module.kind() == "atom" => Some(atom_text(module, &ctx.walk_source())),
        Some(module) => {
            if module.kind() != "macro_call_expr"
                || !module.child_by_field_name("name").is_some_and(|n| ctx.walk_source().node_text(n) == "MODULE")
            {
                return;
            }
            None
        }
        None => None,
    };
    let bare = atom_text(callee, &ctx.walk_source());
    let name = module.as_ref().map_or_else(|| bare.clone(), |m| format!("{m}::{bare}"));
    ctx.add_ref(format!("{name}/{}", named_arg_count(node.child_by_field_name("args"))), EdgeKind::Calls, node);
    if module.as_deref() == Some("gen_server") && matches!(bare.as_str(), "call" | "cast" | "send_request") {
        erlang_server_call(node, &bare, ctx, state);
    }
    erlang_mfa_call(node, &bare, module.as_deref(), ctx);
}
