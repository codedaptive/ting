//! The SvelteKit navigation resolver (fork frameworks/sveltekit-router.ts:126-181): `goto('/x')` and
//! `redirect(303, '/x')` become `navigates` edges to the page serving the path. The fork's `navigation` field
//! (:138-142) feeds a reopen path this port does not have, and is not ported.

use crate::nav_languages::NAV_LANGUAGES;
use crate::resolve_sveltekit_navigation::resolve_sveltekit_navigation;
use resolve_framework_package_deps::depends_on;
use resolve_framework_route_table::RootedRouteTable;
use resolve_framework_api::FrameworkResolver;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::Node;
use std::sync::Mutex;

#[derive(Default)]
pub struct SveltekitRouterFramework {
    // The route nodes last read and the table built from them, rebuilt when the nodes differ and emptied by
    // clear_caches; the fork caches per context in a WeakMap keyed on the node array's identity (:75-80).
    pub table_cache: Mutex<(Vec<Node>, RootedRouteTable)>,
}

impl FrameworkResolver for SveltekitRouterFramework {
    fn name(&self) -> &str {
        "sveltekit-router"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&NAV_LANGUAGES)
    }
    // :130-132: a SvelteKit app declares `@sveltejs/kit` in a manifest.
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(depends_on(ctx, &["@sveltejs/kit"]))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_sveltekit_navigation(r, ctx, self)
    }
    // :112-113,134-136: exactly `goto` and `redirect`.
    fn claims_reference(&self, name: &str) -> bool {
        matches!(name, "goto" | "redirect")
    }
    fn clear_caches(&self) {
        *self
            .table_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Default::default();
    }
}
