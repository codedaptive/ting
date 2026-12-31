use ::resolve_base::context::ResolutionContext;
use crate::driver::go::GoMemo;
use crate::name_match::{is_lexically_reachable, is_visible_across_files_with_rust};
use crate::rust::RustMemo;
use ::resolve_base::types::{is_inheritance_ref, UnresolvedRef};
use ::shared::{Node, NodeKind};

fn nested_type(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some((owner, _)) = node.qualified_name.rsplit_once("::") else {
        return false;
    };
    ctx.shared_nodes_in_file(&node.file_path).iter().any(|parent| {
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

pub(super) fn is_name_pick_eligible_with_rust(
    node: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    rust: &RustMemo,
) -> bool {
    if is_inheritance_ref(r) && node.id == r.from_node_id {
        return false;
    }
    if !is_lexically_reachable(node, r, ctx) {
        return false;
    }
    node.file_path == r.file_path
        || (!nested_type(node, ctx) && is_visible_across_files_with_rust(node, r, ctx, rust, &GoMemo::default()))
}
