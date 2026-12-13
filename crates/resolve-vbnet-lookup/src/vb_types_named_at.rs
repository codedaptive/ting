//! `vb_types_named_at`: the project types a VB.NET type name written at a site means.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

use crate::vb_base_type_names_around::vb_base_type_names_around;
use crate::vb_ends_with::vb_ends_with;
use crate::vb_unalias::vb_unalias;
use crate::vb_types_named::VbTypesNamed;
use resolve_vbnet_source::{read_vb_project_info, same_vb_project, vb_enclosing_type, vb_full_segments, vb_imported_namespaces, vb_project_of, vb_project_types_named, vb_types_around};
use resolve_vbnet_types::VbType;

/// The project types of one of `kinds` that `written` means where it is written, as VB.NET looks a type up (fork
/// `typesNamedAt`, vbnet-receivers.ts:786-855; callers pass `VB_TYPE_KINDS` for the fork's default). The name is
/// unaliased by its file's imports; a written qualifier must end the candidate's container (its full segments but
/// the last). With no site (no file), every such candidate, never ambiguous. Else the first tier that holds any: the
/// candidates whose container is a prefix of the site's innermost type's full segments (the project root namespace
/// with no type around), the deepest container only; with no qualifier, those nested in a type whose name the site's
/// types or what they inherit carry; those whose container is a namespace the file imports; then, with a qualifier,
/// all the candidates, else those not nested in a class. The tier narrows to the written file's project's when it
/// has any. `ambiguous` when more than one distinct project and qualified name (case aside) is left; the written
/// file's owners come first.
pub fn vb_types_named_at(written: &VbType, ctx: &dyn ResolutionContext, kinds: &[NodeKind]) -> VbTypesNamed {
    let t = match written.file.as_deref() {
        Some(file) if !file.is_empty() => vb_unalias(written, file, ctx),
        _ => written.clone(),
    };
    let mut candidates = vb_project_types_named(&t.name, ctx, kinds);
    if let Some(qualifier) = &t.qualifier {
        candidates.retain(|c| vb_ends_with(&container(c, ctx), qualifier));
    }
    let file = match t.file.as_deref() {
        Some(file) if !file.is_empty() && !candidates.is_empty() => file,
        _ => return VbTypesNamed { owners: candidates, ambiguous: false },
    };
    let mut tier = site_tier(&t, file, &candidates, ctx);
    let own: Vec<Node> = tier.iter().filter(|c| same_vb_project(&c.file_path, file, ctx)).cloned().collect();
    if !own.is_empty() {
        tier = own;
    }
    // One type's partial parts are one type. The fork keys a file in no project as the string `null`.
    let distinct: HashSet<String> = tier
        .iter()
        .map(|c| {
            let project = vb_project_of(&c.file_path, ctx).unwrap_or_else(|| "null".to_string());
            format!("{project}|{}", c.qualified_name.to_lowercase())
        })
        .collect();
    let (mut owners, rest): (Vec<Node>, Vec<Node>) = tier.into_iter().partition(|c| c.file_path == file);
    owners.extend(rest);
    VbTypesNamed { owners, ambiguous: distinct.len() > 1 }
}

/// A candidate's container: its full segments but the last.
fn container(c: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut segments = vb_full_segments(c, ctx);
    segments.pop();
    segments
}

/// The first of the fork's lookup tiers (vbnet-receivers.ts:815-844) that holds a candidate.
fn site_tier(t: &VbType, file: &str, candidates: &[Node], ctx: &dyn ResolutionContext) -> Vec<Node> {
    let line = t.line.unwrap_or(0);
    let tier = container_tier(file, line, candidates, ctx);
    if !tier.is_empty() {
        return tier;
    }
    if t.qualifier.is_none() {
        let bases = vb_base_type_names_around(file, line, ctx);
        let tier: Vec<Node> = candidates
            .iter()
            .filter(|c| bases.contains(&vb_enclosing_type(c, ctx).map(|e| e.name.to_lowercase()).unwrap_or_default()))
            .cloned()
            .collect();
        if !tier.is_empty() {
            return tier;
        }
    }
    let imports = vb_imported_namespaces(file, ctx);
    let tier: Vec<Node> =
        candidates.iter().filter(|c| imports.contains(&container(c, ctx).join("."))).cloned().collect();
    if !tier.is_empty() || t.qualifier.is_some() {
        return if tier.is_empty() { candidates.to_vec() } else { tier };
    }
    candidates.iter().filter(|c| vb_enclosing_type(c, ctx).is_none()).cloned().collect()
}

/// The candidates declared in or nested in a type around the site: those whose container is a prefix of the
/// innermost type's full segments (the file's project root namespace with none), the deepest container only.
fn container_tier(file: &str, line: u32, candidates: &[Node], ctx: &dyn ResolutionContext) -> Vec<Node> {
    let site_path = match vb_types_around(file, line, ctx).first() {
        Some(site) => vb_full_segments(site, ctx),
        None => read_vb_project_info(file, ctx).root,
    };
    let mut tier = Vec::new();
    let mut best = None;
    for c in candidates {
        let held = container(c, ctx);
        if !site_path.starts_with(&held) {
            continue;
        }
        if best.is_none_or(|b| held.len() > b) {
            best = Some(held.len());
            tier = vec![c.clone()];
        } else if best == Some(held.len()) {
            tier.push(c.clone());
        }
    }
    tier
}
