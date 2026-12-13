//! Resolve a Swift base name to the first indexed Objective-C bridge candidate.
//! The fork's 0.6 confidence reflects a bridge-name guess rather than an exact in-language match.

use crate::objc_candidates::objc_candidates;
use crate::swift_objc_framework::SwiftObjcFramework;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::ResolvedBy;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;

pub(crate) fn resolve_swift_call_to_objc(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    framework: &SwiftObjcFramework,
) -> Option<ResolvedRef> {
    Some(ResolvedRef::new(
        r,
        &objc_candidates(r.reference_name.rsplit('.').next()?, ctx, framework)
            .first()?
            .id,
        0.6,
        ResolvedBy::Framework,
    ))
}
