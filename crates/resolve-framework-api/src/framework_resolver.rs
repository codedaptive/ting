//! The language-scoped framework extension points.

use crate::framework_extraction_result::FrameworkExtractionResult;
use resolve_base_model::context::ResolutionContext;
use resolve_scope_data::RustMemo;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// A project's framework conventions, with optional extraction and exclusive reference ownership.
pub trait FrameworkResolver {
    fn name(&self) -> &str;
    /// An absent list applies universally; an empty list applies nowhere.
    fn languages(&self) -> Option<&[Language]> {
        None
    }
    /// Overrides `languages` for resolution, claims and ownership, but not extraction.
    fn resolve_languages(&self) -> Option<&[Language]> {
        None
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String>;
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        rust: &RustMemo,
    ) -> Option<ResolvedRef>;
    /// Admit a spelling that no indexed declaration carries.
    fn claims_reference(&self, _name: &str) -> bool {
        false
    }
    /// Prevent ordinary matching even when framework resolution finds no target.
    fn owns_reference(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        false
    }
    fn extract(&self, _file: &str, _content: &str) -> FrameworkExtractionResult {
        FrameworkExtractionResult::default()
    }
    fn clear_caches(&self) {}
}
