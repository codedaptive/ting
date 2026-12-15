//! A `.tfvars` file holds no blocks, only top-level `name = value` assignments, each of which sets the root
//! module's variable of that name: reference `var.<name>` from the file node so "what sets var.region" is answerable.

use super::{named_child_of_kind, push_ref};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;

/// True (handled, the value not walked) for a top-level attribute of a `.tfvars` file, with or without a name;
/// false for anything else, which the default walker descends.
pub(crate) fn reference_tfvars_assignment(node: Node, ctx: &mut ExtractorContext) -> bool {
    let top_level = node.parent().filter(|p| p.kind() == "body").and_then(|body| body.parent());
    if node.kind() != "attribute"
        || !ctx.file_path.ends_with(".tfvars")
        || top_level.is_none_or(|p| p.kind() != "config_file")
    {
        return false;
    }
    let file_id = ctx.node_stack.first().cloned();
    if let (Some(id), Some(file_id)) = (named_child_of_kind(node, "identifier"), file_id) {
        let name = format!("var.{}", ctx.walk_source().node_text(id));
        push_ref(ctx, &file_id, name, EdgeKind::References, node);
    }
    true
}
