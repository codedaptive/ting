//! SwiftUI conventions; the kernel's view/app struct is already the only node needed.

use crate::resolve_swiftui::resolve_swiftui;
use ::resolve_base_model::context::ResolutionContext;
use resolve_framework_api::FrameworkResolver;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

pub struct SwiftuiFramework;

impl FrameworkResolver for SwiftuiFramework {
    fn name(&self) -> &str {
        "swiftui"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Swift])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_swiftui(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_swiftui(r, ctx)
    }
}

/// SwiftUI import and literal Xcode project/workspace detection.
pub(crate) fn detect_swiftui(ctx: &dyn ResolutionContext) -> bool {
    let files = ctx.get_all_files();
    if files
        .iter()
        .filter(|file| file.ends_with(".swift"))
        .any(|file| {
            ctx.read_file(file)
                .is_some_and(|text| text.contains("import SwiftUI"))
        })
    {
        return true;
    }
    files
        .iter()
        .any(|file| file.ends_with(".xcodeproj") || file.ends_with(".xcworkspace"))
}
