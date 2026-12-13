//! The ASP.NET framework resolver (fork 4fdda779 src/resolution/frameworks/csharp.ts:13-138).

use crate::detect_aspnet::detect_aspnet;
use crate::resolve_aspnet::resolve_aspnet;
use resolve_framework_api::FrameworkResolver;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use ::shared_model::Language;

pub struct AspnetFramework;

impl FrameworkResolver for AspnetFramework {
    fn name(&self) -> &str {
        "aspnet"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Csharp])
    }
    // csharp.ts:15-18: a Razor page's names (`@model CheckoutModel`, a component tag) resolve by the same rules.
    fn resolve_languages(&self) -> Option<&[Language]> {
        Some(&[Language::Csharp, Language::Razor])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_aspnet(ctx))
    }
    fn resolve(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, _rust: &RustMemo) -> Option<ResolvedRef> {
        resolve_aspnet(r, ctx)
    }
}
