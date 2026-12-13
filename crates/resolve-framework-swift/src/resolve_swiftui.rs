//! SwiftUI's ordered view, view-model and model conventions.

use ::resolve_base::context::ResolutionContext;
use resolve_framework_api::framework_result;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::NodeKind;
use regex::Regex;
use std::sync::LazyLock;

/// A capitalized all-letter name of two or more letters, as a SwiftUI model type is written.
static MODEL_NAME: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^[A-Z][a-zA-Z]+$"));

pub(crate) fn resolve_swiftui(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    if r.language != Language::Swift {
        return None;
    }
    let name = &r.reference_name;
    if name.ends_with("View") && name.starts_with(|ch: char| ch.is_ascii_uppercase()) {
        if let Some(found) = framework_result(
            r,
            ctx,
            &[NodeKind::Struct],
            &["/Views/", "/View/", "/Screens/", "/Components/", "/UI/"],
            0.85,
        ) {
            return Some(found);
        }
    }
    if ["ViewModel", "Store", "Manager"]
        .iter()
        .any(|suffix| name.ends_with(suffix))
    {
        if let Some(found) = framework_result(
            r,
            ctx,
            &[NodeKind::Class],
            &[
                "/ViewModels/",
                "/ViewModel/",
                "/Stores/",
                "/Managers/",
                "/Services/",
            ],
            0.85,
        ) {
            return Some(found);
        }
    }
    if MODEL_NAME.as_ref().ok()?.is_match(name) {
        return framework_result(
            r,
            ctx,
            &[NodeKind::Struct, NodeKind::Class],
            &["/Models/", "/Model/", "/Entities/", "/Domain/"],
            0.7,
        );
    }
    None
}
