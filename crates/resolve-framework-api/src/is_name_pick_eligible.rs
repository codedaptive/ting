//! Shared eligibility for framework name pickers.

use ::resolve_base::context::ResolutionContext;
use resolve_go_memo::GoMemo;
use resolve_visibility::is_lexically_reachable;
use resolve_rust_context::is_visible_across_files;
use ::resolve_base::types::{is_inheritance_ref, UnresolvedRef};
use ::shared::{Node, NodeKind};

fn nested_type(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some((owner, _)) = node.qualified_name.rsplit_once("::") else {
        return false;
    };
    ctx.get_nodes_in_file(&node.file_path).iter().any(|parent| {
        parent.qualified_name == owner
            && matches!(
                parent.kind,
                NodeKind::Class
                    | NodeKind::Struct
                    | NodeKind::Interface
                    | NodeKind::Enum
                    | NodeKind::Trait
                    | NodeKind::Protocol
            )
    })
}

/// The fork's pickByNameAndKind filter excludes self for inheritance and requires lexical
/// reachability, plus either the same file or cross-file visibility without a nested type owner.
pub fn is_name_pick_eligible(node: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if is_inheritance_ref(r) && node.id == r.from_node_id {
        return false;
    }
    if !is_lexically_reachable(node, r, ctx) {
        return false;
    }
    node.file_path == r.file_path
        // `FrameworkResolver::resolve` carries no GoMemo, so the framework pick reads Go package clauses with a
        // fresh memo on each call.
        || (!nested_type(node, ctx) && is_visible_across_files(node, r, ctx, &GoMemo::default()))
}
