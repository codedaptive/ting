//! `vb_project_types_named`: the project's VB.NET types of a name.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

/// The project's VB.NET nodes of one of `kinds` named `name`, case aside, in index order (fork `projectTypesNamed`,
/// vbnet-receivers.ts:437-440; its default kinds are `VB_TYPE_KINDS`).
pub fn vb_project_types_named(name: &str, ctx: &dyn ResolutionContext, kinds: &[NodeKind]) -> Vec<Node> {
    ctx.shared_nodes_by_lower_name(&name.to_lowercase())
        .iter()
        .filter(|n| n.language == Language::Vbnet && kinds.contains(&n.kind))
        .cloned()
        .collect()
}
