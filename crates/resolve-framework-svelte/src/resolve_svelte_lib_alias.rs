//! SvelteKit's `$lib/` import alias (fork 4fdda779 src/resolution/frameworks/svelte.ts:105-124): `$lib/x` names
//! `src/lib/x`, tried with the fork's suffixes in order; the first existing file with nodes wins.

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, ReferenceKind};

/// svelte.ts:111, in the fork's order: the exact path, then file extensions, then a directory's index.
const SUFFIXES: [&str; 6] = ["", ".ts", ".js", ".svelte", "/index.ts", "/index.js"];

/// The fork's confidence. The driver treats >= 0.9 as decisive (driver/framework_candidates.rs), so a `$lib/` hit
/// ends the framework search in discovery order, as it does in the fork.
const LIB_ALIAS_CONFIDENCE: f64 = 0.9;

pub(crate) fn resolve_svelte_lib_alias(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
        return None;
    }
    let base = format!("src/lib/{}", r.reference_name.strip_prefix("$lib/")?);
    SUFFIXES.iter().find_map(|suffix| {
        let path = format!("{base}{suffix}");
        if !ctx.file_exists(&path) {
            return None;
        }
        let first = ctx.get_nodes_in_file(&path).into_iter().next()?;
        Some(ResolvedRef::new(r, &first.id, LIB_ALIAS_CONFIDENCE, ResolvedBy::Framework))
    })
}
