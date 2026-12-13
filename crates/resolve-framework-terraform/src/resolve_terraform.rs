//! `resolve_terraform`: a plain Terraform reference within its module directory (fork 4fdda779
//! src/resolution/frameworks/terraform.ts:70-111).

use ::resolve_base_paths::dir_of;
use crate::nearest_ancestor_match::nearest_ancestor_match;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{Node, NodeKind};

/// The declaration a `var.`, `local.`, `module.`, resource or `provider.` reference names: one in the reference's own
/// directory (0.95); for a `.tfvars` `var.`, the nearest ancestor directory's (0.9); for a `provider.`, the nearest
/// ancestor's provider configuration (0.9). Anything else is no edge: Terraform cannot reach across module
/// directories except through module inputs and outputs (terraform.ts:107-111).
pub(crate) fn resolve_terraform(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    let ref_dir = dir_of(&r.file_path);
    let candidates = ctx.get_nodes_by_qualified_name(name);
    let found = |n: &Node, confidence| ResolvedRef::new(r, &n.id, confidence, ResolvedBy::Framework);
    if let Some(same_dir) = candidates.iter().find(|c| dir_of(&c.file_path) == ref_dir) {
        return Some(found(same_dir, 0.95));
    }
    // terraform.ts:84-92: var-files set root module variables and often sit in a subdirectory (`envs/prod.tfvars`).
    if r.file_path.ends_with(".tfvars") && name.starts_with("var.") {
        if let Some(up) = nearest_ancestor_match(&candidates, ref_dir) {
            return Some(found(up, 0.9));
        }
    }
    // terraform.ts:94-105: provider configurations are inherited down the module tree; only a configuration
    // (a namespace node) declared above counts, and a `provider.` reference never falls through.
    if name.starts_with("provider.") {
        let configs: Vec<Node> = candidates.into_iter().filter(|c| c.kind == NodeKind::Namespace).collect();
        return nearest_ancestor_match(&configs, ref_dir).map(|up| found(up, 0.9));
    }
    None
}
