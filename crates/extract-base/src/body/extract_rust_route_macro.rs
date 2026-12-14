//! Rocket route-registration macros, `routes![…]` and `catchers![…]` (f2b04c92 tree-sitter.ts:7219-7276).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// The handler paths live in a flat token tree the call walker cannot see (`[ id :: id , id … ]`); each
/// comma-separated run of identifiers is one path, referenced at its first token. Only the top token tree is read,
/// so a bracketed group inside names nothing.
pub(crate) fn extract_rust_route_macro(ctx: &mut NativeWalker, node: Node) {
    if ctx.extractor.language() != Language::Rust {
        return;
    }
    let named = node
        .named_child(0)
        .is_some_and(|m| matches!(ctx.walk_source().node_text(m), "routes" | "catchers"));
    let mut cursor = node.walk();
    let token_tree = node.named_children(&mut cursor).find(|c| c.kind() == "token_tree");
    let (true, Some(token_tree)) = (named, token_tree) else {
        return;
    };
    if ctx.node_stack.last().is_none_or(|id| id.is_empty()) {
        return;
    }
    let mut parts: Vec<&str> = Vec::new();
    let mut first: Option<Node> = None;
    let mut paths = Vec::new();
    let mut cursor = token_tree.walk();
    for token in token_tree.children(&mut cursor) {
        match token.kind() {
            "identifier" => {
                first.get_or_insert(token);
                parts.push(ctx.walk_source().node_text(token));
            }
            "," => paths.extend(first.take().map(|at| (std::mem::take(&mut parts).join("::"), at))),
            _ => {}
        }
    }
    paths.extend(first.map(|at| (parts.join("::"), at)));
    for (path, at) in paths {
        ctx.add_ref(path, EdgeKind::References, at);
    }
}
