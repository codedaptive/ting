//! The Astro framework resolver (fork 4fdda779 src/resolution/frameworks/astro.ts:28-160): applies to every language
//! (the fork lists none), detects Astro from `package.json` or `.astro` files (:31-49), resolves page components, the
//! `Astro` global, `astro:*` virtual modules and PascalCase components (:51-102), and extracts `src/pages/` routes
//! (:104-159).

use crate::detect_astro::detect_astro;
use crate::extract_astro_routes::extract_astro_routes;
use crate::resolve_astro::resolve_astro;
use resolve_framework_syntax::now_millis;
use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;

pub struct AstroFramework;

impl FrameworkResolver for AstroFramework {
    fn name(&self) -> &str {
        "astro"
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_astro(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_astro(r, ctx)
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_astro_routes(file, content, now_millis())
    }
}
