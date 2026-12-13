//! `objc_receiver_call`: an Objective-C message on a receiver whose declaration gives its class.

use resolve_method_on_type::TypeSearch;
use resolve_method_owners::is_undeclared_type_name;
use resolve_method_on_type::resolve_method_on_pinned_type;
use resolve_local_types::infer_local_receiver_type;
use resolve_objc_members::objc_member_receiver_type;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// `receiver.method` at `r` for an Objective-C dotted call, in the fork's order (`matchMethodCall`): the receiver's
/// class is what a local or parameter of the calling method declares (`infer_local_receiver_type`,
/// name-matcher.ts:24588-24591), else what an ivar or property of the class around the call declares
/// (`objc_member_receiver_type`, :24631-24635). With a class, its `method` decides at 0.9 by instance method
/// (:24834-24842), unpinned: the fork's `importedFqn` (:24793-24802) is for Java, Kotlin, Go and the JS family only.
/// A class the project declares no owner of is an outside class's, so no edge (`is_undeclared_type_name`, :24896).
/// `Some(None)` decides no edge; `None` leaves the call open, as a receiver of no read class, or of a project class
/// without the method, does.
pub(crate) fn objc_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    let type_name = infer_local_receiver_type(receiver, r, ctx)
        .or_else(|| objc_member_receiver_type(receiver, r, ctx))?;
    if let Some(found) =
        resolve_method_on_pinned_type(&type_name, method, r, ctx, TypeSearch { memo: swift, resolver: None }, 0.9, ResolvedBy::InstanceMethod, None)
    {
        return Some(Some(found));
    }
    let simple = type_name.rsplit('.').next().unwrap_or(&type_name);
    is_undeclared_type_name(simple, r, ctx).then_some(None)
}
