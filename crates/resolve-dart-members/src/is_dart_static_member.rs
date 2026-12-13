//! `is_dart_static_member`: is a Dart member reached through its type?

use resolve_dart_scope::is_dart_constructor;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// Whether the member `m` of a Dart type is reached through the type itself (fork `isDartStaticMember`,
/// `name-matcher.ts:5914-5916`): a static member, a constant, an enum value, or a named constructor or factory
/// (`factory ProviderContainer.test(…)`, `is_dart_constructor`); not an instance member sharing a constructor's
/// name (`AsyncValue`'s `error` getter beside its `AsyncValue.error(…)` factory).
pub(crate) fn is_dart_static_member(m: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    m.is_static == Some(true)
        || m.kind == NodeKind::Constant
        || m.kind == NodeKind::EnumMember
        || is_dart_constructor(m, ctx, memo)
}
