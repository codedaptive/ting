//! `vb_enclosing_type`: the VB.NET type a type is nested in.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

use crate::vb_type_kinds::VB_TYPE_KINDS;
use resolve_vbnet_kinds::is_vb_module;

/// The VB.NET class, structure or interface `n` is nested in: the first such node of `n`'s qualified name up to its
/// last `::`; `None` when the name has no `::`, there is none, or that owner is a `Module` (fork `enclosingType`,
/// vbnet-receivers.ts:744-751).
pub fn vb_enclosing_type(n: &Node, ctx: &dyn ResolutionContext) -> Option<Node> {
    let parent_qn = &n.qualified_name[..n.qualified_name.rfind("::")?];
    let parent = ctx
        .get_nodes_by_qualified_name(parent_qn)
        .into_iter()
        .find(|p| p.language == Language::Vbnet && VB_TYPE_KINDS.contains(&p.kind))?;
    (!is_vb_module(parent_qn, ctx)).then_some(parent)
}
