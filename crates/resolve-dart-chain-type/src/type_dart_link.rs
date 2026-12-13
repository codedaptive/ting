//! `type_dart_link`: what one link of a Dart chain makes of the value before it.

use resolve_dart_chain_text::DartChainLink;
use resolve_dart_scope::DART_TYPE_KINDS;
use resolve_dart_members::{dart_member_of, dart_static_member, is_dart_setter};
use crate::dart_call_result::dart_call_result;
use crate::dart_constant_type::dart_constant_type;
use crate::dart_field_type::dart_field_type;
use crate::dart_owner_of::dart_owner_of;
use crate::dart_value::DartValue;
use crate::type_dart_member_use::type_dart_member_use;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

/// What `link` makes of `value` (fork `typeDartLink`, `name-matcher.ts:5798-5822`). A subscript is not typed. On a
/// type, the link is a static member (`static_link`). On an instance, it is the member, other than a setter, the
/// type's lineage declares (past the type's own after `super.`), used as `type_dart_member_use` says; with none, an
/// uncalled link is a field, which mints no node, so its declared type is read from the class (`dart_field_type`).
pub(crate) fn type_dart_link(
    value: &DartValue,
    link: &DartChainLink,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<DartValue> {
    if link.index {
        return None;
    }
    if value.is_static {
        return static_link(value, link, r, ctx, memo, depth);
    }
    let not_setter = |n: &Node| !is_dart_setter(n, ctx, memo);
    if let Some((member, _)) =
        dart_member_of(&value.type_name, &link.name, r, ctx, memo, &not_setter, u32::from(value.via_super))
    {
        return type_dart_member_use(&member, link, r, ctx, memo);
    }
    if link.call {
        return None;
    }
    let field = dart_field_type(&value.type_name, &link.name, r, ctx, memo, depth)?;
    Some(DartValue { type_name: field, ..DartValue::default() })
}

/// What a link makes of a type (fork `name-matcher.ts:5800-5815`): its static member, of the `owner` file's type when
/// the chain said. With none, a call of a type the project declares is a constructor the index holds no node for
/// (`BlocProvider.value(…)`), an instance. An enum value read is an instance, called nothing; a static constant is
/// the value it holds (`FutureProvider.autoDispose`), or what that value's `call` returns; any other member is used
/// as `type_dart_member_use` says.
fn static_link(
    value: &DartValue,
    link: &DartChainLink,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<DartValue> {
    let owner = dart_owner_of(value);
    let instance = |type_name: String| DartValue { type_name, ..DartValue::default() };
    let Some(member) = dart_static_member(&value.type_name, &link.name, r, ctx, memo, owner.as_deref()) else {
        let declared = |n: &Node| n.language == Language::Dart && DART_TYPE_KINDS.contains(&n.kind);
        let constructs = link.call && ctx.get_nodes_by_name(&value.type_name).iter().any(declared);
        return constructs.then(|| instance(value.type_name.clone()));
    };
    match member.kind {
        NodeKind::EnumMember => (!link.call).then(|| instance(value.type_name.clone())),
        NodeKind::Constant => {
            let held = dart_constant_type(&member, r, ctx, memo, depth)?;
            if link.call {
                return dart_call_result(&held, &link.type_args, r, ctx, memo);
            }
            Some(instance(held))
        }
        _ => type_dart_member_use(&member, link, r, ctx, memo),
    }
}
