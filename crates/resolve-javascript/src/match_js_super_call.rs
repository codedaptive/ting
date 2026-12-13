//! `match_js_super_call`: the method a TS/JS `super.name(…)` call runs.

use crate::class_member_around::class_member_around;
use crate::inherited_method::inherited_method;
use crate::writes_class_before::writes_class_before;
use resolve_written_receiver::is_js_super_call_site;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// The method a TS/JS call written `super.name(…)` runs (fork `matchJsSuperCall`, `js-super-calls.ts:46-60`): the
/// nearest method of that name, static or instance as the calling member is, among the ancestors the class `extends`,
/// at 0.9 (`Some(Some(edge))`); `Some(None)` when no ancestor the project declares has it, so nothing is linked by
/// name. `None` when the call is not written on `super`, or the index cannot place it in a member of a class (an
/// object literal's method, a class expression's), which leaves it to the other strategies. `imports` resolves the
/// imports an `extends` clause names to the classes they bind (`inherited_method`).
pub fn match_js_super_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    if !is_js_super_call_site(r, ctx) {
        return None;
    }
    let (member, cls) = class_member_around(ctx.get_node_by_id(&r.from_node_id)?, ctx)?;
    if writes_class_before(&member, r, ctx) {
        return None;
    }
    let target = inherited_method(&cls, &r.reference_name, member.is_static == Some(true), ctx, imports);
    Some(target.map(|t| ResolvedRef::new(r, &t.id, 0.9, ResolvedBy::InstanceMethod)))
}
