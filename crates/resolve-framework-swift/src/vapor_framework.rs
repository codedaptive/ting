//! Vapor route extraction and Swift handler/model conventions.

use crate::extract_vapor::extract_vapor;
use crate::resolve_vapor::resolve_vapor;
use ::resolve_base_model::context::ResolutionContext;
use resolve_framework_syntax::now_millis;
use resolve_framework_api::FrameworkExtractionResult;
use resolve_framework_api::FrameworkResolver;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use regex::Regex;
use std::sync::LazyLock;

/// A Vapor handler reference: an optional dotted type path, `@`, then the method name.
static HANDLER_REFERENCE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"^((?:[A-Za-z_][A-Za-z0-9_]*\.)*[A-Za-z_][A-Za-z0-9_]*)?@([A-Za-z_][A-Za-z0-9_]*)$",
    )
});

pub struct VaporFramework;

impl FrameworkResolver for VaporFramework {
    fn name(&self) -> &str {
        "vapor"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Swift])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_vapor(ctx))
    }
    fn claims_reference(&self, name: &str) -> bool {
        HANDLER_REFERENCE
            .as_ref()
            .is_ok_and(|pattern| pattern.is_match(name))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_vapor(r, ctx)
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_vapor(file, content, now_millis())
    }
}

/// Vapor detection checks the root manifest, then Swift imports.
pub(crate) fn detect_vapor(ctx: &dyn ResolutionContext) -> bool {
    if ctx
        .read_file("Package.swift")
        .is_some_and(|text| text.contains("vapor"))
    {
        return true;
    }
    ctx.get_all_files()
        .iter()
        .filter(|file| file.ends_with(".swift"))
        .any(|file| {
            ctx.read_file(file)
                .is_some_and(|text| text.contains("import Vapor"))
        })
}
