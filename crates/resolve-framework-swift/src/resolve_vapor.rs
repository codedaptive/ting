//! Vapor handlers precede controller, Fluent model and middleware conventions.

use crate::resolve_vapor_handler::resolve_vapor_handler;
use crate::vapor_framework::VaporFramework;
use ::resolve_base_model::context::ResolutionContext;
use resolve_visibility::framework_result;
use resolve_framework_api::FrameworkResolver;
use ::resolve_base_model::types::ResolvedBy;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use regex::Regex;
use std::sync::LazyLock;

/// A capitalized all-letter name of two or more letters, as a Fluent model type is written.
static MODEL_NAME: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^[A-Z][a-zA-Z]+$"));

pub(crate) fn resolve_vapor(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if r.language != Language::Swift {
        return None;
    }
    let name = &r.reference_name;
    if VaporFramework.claims_reference(name) {
        let (owner, method) = name.split_once('@')?;
        let target = resolve_vapor_handler((!owner.is_empty()).then_some(owner), method, r, ctx)?;
        return Some(ResolvedRef::new(r, &target, 0.9, ResolvedBy::Framework));
    }
    if name.ends_with("Controller") {
        if let Some(found) = framework_result(
            r,
            ctx,
            &[NodeKind::Class, NodeKind::Struct],
            &["/Controllers/", "/Controller/", "/Routes/"],
            0.85,
        ) {
            return Some(found);
        }
    }
    // The fork tries PascalCase models before middleware, even for a `…Middleware` class.
    if MODEL_NAME.as_ref().ok()?.is_match(name) {
        if let Some(found) = framework_result(
            r,
            ctx,
            &[NodeKind::Class],
            &["/Models/", "/Model/", "/Entities/", "/Database/"],
            0.75,
        ) {
            return Some(found);
        }
    }
    if name.ends_with("Middleware") {
        return framework_result(
            r,
            ctx,
            &[NodeKind::Class, NodeKind::Struct],
            &["/Middleware/", "/Middlewares/"],
            0.8,
        );
    }
    None
}
