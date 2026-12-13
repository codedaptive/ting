//! Route bridge references by their source language, leaving other languages to ordinary resolution.

use crate::resolve_objc_call_to_swift::resolve_objc_call_to_swift;
use crate::resolve_swift_call_to_objc::resolve_swift_call_to_objc;
use crate::swift_objc_framework::SwiftObjcFramework;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

pub(crate) fn resolve_swift_objc(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    framework: &SwiftObjcFramework,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Swift => resolve_swift_call_to_objc(r, ctx, framework),
        Language::Objc => resolve_objc_call_to_swift(r, ctx),
        _ => None,
    }
}
