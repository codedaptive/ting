//! `vb_types_in_namespace`: the project types of one name declared directly in a namespace.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use crate::vb_read_type_kinds::VB_READ_TYPE_KINDS;
use resolve_vbnet_source::{same_vb_project, vb_full_segments, vb_project_of, vb_project_types_named};

/// The project types (`VB_READ_TYPE_KINDS`) named `name` declared directly in namespace `ns` (full segments), narrowed
/// to `r`'s project's when it has any (SCrawler's projects share a root namespace); `None` when that leaves more than
/// one distinct project and qualified name (case aside), else `r`'s file's first (fork `typesInNamespace`,
/// vbnet-receivers.ts:911-925).
pub fn vb_types_in_namespace(
    ns: &[String],
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Vec<Node>> {
    let key = ns.join(".");
    let mut found: Vec<Node> = vb_project_types_named(name, ctx, &VB_READ_TYPE_KINDS)
        .into_iter()
        .filter(|c| {
            let mut segments = vb_full_segments(c, ctx);
            segments.pop();
            segments.join(".") == key
        })
        .collect();
    let own: Vec<Node> = found.iter().filter(|c| same_vb_project(&c.file_path, &r.file_path, ctx)).cloned().collect();
    if !own.is_empty() {
        found = own;
    }
    // The fork keys a file in no project as the string `null`.
    let distinct: HashSet<String> = found
        .iter()
        .map(|c| {
            let project = vb_project_of(&c.file_path, ctx).unwrap_or_else(|| "null".to_string());
            format!("{project}|{}", c.qualified_name.to_lowercase())
        })
        .collect();
    if distinct.len() > 1 {
        return None;
    }
    let (mut owners, rest): (Vec<Node>, Vec<Node>) = found.into_iter().partition(|c| c.file_path == r.file_path);
    owners.extend(rest);
    Some(owners)
}
