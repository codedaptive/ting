//! The Svelte framework resolver (fork 4fdda779 src/resolution/frameworks/svelte.ts:46-190): applies to Svelte,
//! TypeScript and JavaScript references, resolves the `$lib/` alias (:108-125) and the `$app/` and `$env/` modules
//! (:127-135), and extracts a route node for each `+page.svelte` (:154-190). Runes, stores and PascalCase components
//! (:74-149) are not ported.

use crate::detect_svelte::detect_svelte;
use crate::resolve_svelte_lib_alias::resolve_svelte_lib_alias;
use crate::resolve_sveltekit_module::resolve_sveltekit_module;
use crate::svelte_route_node::svelte_route_node;
use resolve_framework_syntax::now_millis;
use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

pub struct SvelteFramework;

impl FrameworkResolver for SvelteFramework {
    fn name(&self) -> &str {
        "svelte"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Svelte])
    }
    // svelte.ts:49-51: a SvelteKit `+page.ts` or `hooks.server.ts` imports `$lib/` and `$app/` (and `.svelte.ts`
    // modules carry runes).
    fn resolve_languages(&self) -> Option<&[Language]> {
        Some(&[Language::Svelte, Language::Typescript, Language::Javascript])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_svelte(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_svelte_lib_alias(r, ctx).or_else(|| resolve_sveltekit_module(r))
    }
    fn extract(&self, file: &str, _content: &str) -> FrameworkExtractionResult {
        FrameworkExtractionResult {
            nodes: svelte_route_node(file, now_millis()).into_iter().collect(),
            ..FrameworkExtractionResult::default()
        }
    }
}
