//! Static gen_server targets reach fixed OTP callback arities; runtime pid/tuple targets stay silent.

use super::{atom_text, ErlangState};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn erlang_server_call(node: Node, function: &str, ctx: &mut ExtractorContext, state: &ErlangState) {
    let Some(target) = node.child_by_field_name("args").and_then(|n| n.named_child(0)) else {
        return;
    };
    let module = match target.kind() {
        "atom" => Some(atom_text(target, &ctx.walk_source())),
        "macro_call_expr" => target.child_by_field_name("name").and_then(|n| {
            let name = ctx.walk_source().node_text(n);
            if name == "MODULE" {
                Some(ctx.file_path.rsplit('/').next().unwrap_or(ctx.file_path).trim_end_matches(".erl").to_string())
            } else {
                state.server_macros.get(name).cloned()
            }
        }),
        _ => None,
    };
    if let Some(module) = module.filter(|m| !m.is_empty()) {
        let handler = if function == "cast" { "handle_cast/2" } else { "handle_call/3" };
        ctx.add_ref(format!("{module}::{handler}"), EdgeKind::Calls, node);
    }
}
