//! Cargo detection and the Rust framework's naming and route extension points.

use crate::extract_rust::extract_rust;
use crate::resolve_rust::resolve_rust;
use resolve_framework_syntax::now_millis;
use ::resolve_base_model::context::ResolutionContext;
use resolve_framework_api::FrameworkExtractionResult;
use resolve_framework_api::FrameworkResolver;
use resolve_rust_context::RustCx;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

pub struct RustFramework;

impl FrameworkResolver for RustFramework {
    fn name(&self) -> &str {
        "rust"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Rust])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(ctx.file_exists("Cargo.toml"))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_rust(r, RustCx { ctx, memo: rust })
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_rust(file, content, now_millis())
    }
}
