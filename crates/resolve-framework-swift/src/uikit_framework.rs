//! UIKit conventions; controllers and views keep their kernel class nodes without duplicates.

use crate::resolve_uikit::resolve_uikit;
use ::resolve_base_model::context::ResolutionContext;
use resolve_framework_api::FrameworkResolver;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

pub struct UikitFramework;

impl FrameworkResolver for UikitFramework {
    fn name(&self) -> &str {
        "uikit"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Swift])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_uikit(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_uikit(r, ctx)
    }
}

/// UIKit detection reads only literal `.swift` indexed files.
pub(crate) fn detect_uikit(ctx: &dyn ResolutionContext) -> bool {
    ctx.get_all_files()
        .iter()
        .filter(|file| file.ends_with(".swift"))
        .any(|file| {
            ctx.read_file(file).is_some_and(|text| {
                ["import UIKit", "UIViewController", "UIView"]
                    .iter()
                    .any(|needle| text.contains(needle))
            })
        })
}
