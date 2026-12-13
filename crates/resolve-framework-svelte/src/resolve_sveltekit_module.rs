//! SvelteKit's framework-provided `$app/` and `$env/` modules (fork 4fdda779 src/resolution/frameworks/svelte.ts:34-44,
//! 127-135): no project file backs them, so an import of one resolves to the importing node.

use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, ReferenceKind};

/// svelte.ts:34-44, in the fork's order. Matched as plain prefixes (svelte.ts:128), so `$app/formsextra` matches too.
const MODULE_PREFIXES: [&str; 9] = [
    "$app/navigation",
    "$app/stores",
    "$app/environment",
    "$app/forms",
    "$app/paths",
    "$env/static/private",
    "$env/static/public",
    "$env/dynamic/private",
    "$env/dynamic/public",
];

/// The fork's confidence (svelte.ts:132): the module is SvelteKit's by name, so the match is certain, and the driver
/// treats >= 0.9 as decisive (driver/framework_candidates.rs).
const MODULE_CONFIDENCE: f64 = 1.0;

pub(crate) fn resolve_sveltekit_module(r: &UnresolvedRef) -> Option<ResolvedRef> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
        return None;
    }
    MODULE_PREFIXES
        .iter()
        .any(|prefix| r.reference_name.starts_with(prefix))
        .then(|| ResolvedRef::new(r, &r.from_node_id, MODULE_CONFIDENCE, ResolvedBy::Framework))
}
