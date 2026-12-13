//! `vb_namespace_named`: the namespace a name written first in a path means where it is written.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use crate::vb_imported_namespaces::vb_imported_namespaces;
use crate::vb_known_namespaces::vb_known_namespaces;
use crate::vb_namespace_around::vb_namespace_around;

/// The known namespace (see `vb_known_namespaces`) `name`, case aside, means at the reference, as full segments, as
/// VB.NET looks one up (fork `namespaceNamed`, vbnet-receivers.ts:888-909): nested in a namespace around the reference,
/// innermost first and top level last, else nested in a namespace the file or its project imports, in import order.
/// `None` when no such namespace is known.
pub fn vb_namespace_named(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Vec<String>> {
    let known = vb_known_namespaces(ctx);
    let key = name.to_lowercase();
    let around = vb_namespace_around(&r.file_path, r.line, ctx);
    let nested = (0..=around.len()).rev().map(|i| around[..i].to_vec());
    let imported = vb_imported_namespaces(&r.file_path, ctx)
        .into_iter()
        .map(|ns| ns.split('.').map(str::to_string).collect::<Vec<_>>());
    nested.chain(imported).find_map(|mut candidate| {
        candidate.push(key.clone());
        known.contains(&candidate.join(".")).then_some(candidate)
    })
}
