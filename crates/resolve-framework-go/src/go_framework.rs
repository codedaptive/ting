//! The Go framework resolver (fork 4fdda779 src/resolution/frameworks/go.ts:13-168): detects a Go project and
//! extracts Gin, Echo, Fiber, Chi and net/http routes. Its handler, service, middleware and model name patterns
//! (go.ts:29-101) are not ported, so `resolve` finds nothing.

use crate::go_routes::go_routes;
use resolve_framework_syntax::now_millis;
use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

pub struct GoFramework;

impl FrameworkResolver for GoFramework {
    fn name(&self) -> &str {
        "go"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Go])
    }
    // go.ts:17-27: a non-empty root go.mod (`if (goMod)` is false for ''), or any indexed .go file.
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(ctx.read_file("go.mod").is_some_and(|text| !text.is_empty())
            || ctx.get_all_files().iter().any(|f| f.ends_with(".go")))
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
        go_routes(file, content, now_millis())
    }
}
