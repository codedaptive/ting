//! The Vue Router resolver (fork frameworks/vue-router.ts:405-556): routes declared in the tables of a file that
//! builds a router (`createRouter`, `createWebHistory`, `createWebHashHistory`, `createMemoryHistory`, `new VueRouter`
//! or `new Router`), holds a `routes: [` or
//! `routes = [` array, imports `vue-router`, or sits in a `router/` or `routes/` path (or is `router.js`, `routes.ts`
//! and the like) become route nodes bound to their components; a table is a `routes: [` or `routes = [` array or a
//! declaration named for routes or routers (:94-111,136). `router.push({ name })`, `router.push('/x')` and
//! `navigateTo('/x')` become `navigates` edges. The fork's `navigation` (:418-422) and `appDependencies` (:408)
//! fields feed paths this port does not have, and are not ported.

use resolve_framework_vue_router::{VueRouteTable, extract_vue_routes};
use crate::resolve_vue_router::resolve_vue_router;
use crate::route_languages::ROUTE_LANGUAGES;
use crate::vue_nav_verb::vue_nav_verb;
use resolve_framework_syntax::now_millis;
use resolve_framework_package_deps::depends_on;
use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use ::shared_model::{Language, Node};
use std::sync::Mutex;

#[derive(Default)]
pub struct VueRouterFramework {
    // The route nodes last read and the table built from them, rebuilt when the nodes differ and emptied by
    // clear_caches; the fork caches per context in a WeakMap keyed on the node array's identity (:251-256).
    pub table_cache: Mutex<(Vec<Node>, VueRouteTable)>,
}

impl FrameworkResolver for VueRouterFramework {
    fn name(&self) -> &str {
        "vue-router"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&ROUTE_LANGUAGES)
    }
    // :410-412: a Vue Router or Nuxt app declares one of them in a manifest.
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(depends_on(ctx, &["vue-router", "nuxt", "nuxt3"]))
    }
    fn resolve(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, _rust: &RustMemo) -> Option<ResolvedRef> {
        resolve_vue_router(r, ctx, self)
    }
    // :414-416: navigation verbs, and the `import:` and `layout:` names `extract` writes. A bare component name such
    // as `Home` is not claimed: it reaches the resolver through the driver's normal admission.
    fn claims_reference(&self, name: &str) -> bool {
        vue_nav_verb(name).is_some() || name.starts_with("import:") || name.starts_with("layout:")
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_vue_routes(file, content, now_millis())
    }
    fn clear_caches(&self) {
        *self.table_cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Default::default();
    }
}
