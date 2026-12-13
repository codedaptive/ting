//! The Express framework resolver (fork 4fdda779 src/resolution/frameworks/express.ts:113-271): detects an
//! Express-style Node project and extracts its route registrations. Its middleware, controller and service name
//! patterns (express.ts:139-191) are not ported, so `resolve` finds nothing; nor is its mount-prefix pass
//! (`postExtract`, express.ts:292-361), so route names keep the path written in their own file.

use crate::express_routes::express_routes;
use resolve_framework_syntax::now_millis;
use resolve_framework_package_deps::depends_on;
use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

pub struct ExpressFramework;

impl FrameworkResolver for ExpressFramework {
    fn name(&self) -> &str {
        "express"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Javascript, Language::Typescript])
    }
    // express.ts:117-137: a declared server dependency in any package.json, or a routes, controllers or middleware
    // file that mentions Express or registers a GET route.
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        if depends_on(ctx, &["express", "fastify", "koa", "hapi", "@hapi/hapi"]) {
            return Ok(true);
        }
        Ok(ctx.get_all_files().iter().any(|file| {
            ["routes", "controllers", "middleware"].iter().any(|dir| file.contains(dir))
                && ctx.read_file(file).is_some_and(|text| {
                    ["express", "app.get", "router.get"].iter().any(|marker| text.contains(marker))
                })
        }))
    }
    fn resolve(
        &self,
        _r: &UnresolvedRef,
        _ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        None
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        express_routes(file, content, now_millis())
    }
}
