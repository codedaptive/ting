//! `dart_link_declared`: whether the type a Dart chain has reached declares a link's member.

use resolve_dart_chain_text::DartChainLink;
use resolve_dart_members::{dart_member_of, dart_static_member, is_dart_setter};
use crate::dart_owner_of::dart_owner_of;
use crate::dart_value::DartValue;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// Whether the type `value` holds declares the member `link` names (fork `dartLinkDeclared`,
/// `name-matcher.ts:5703-5707`): a static member of the type itself (of the `owner` file's, when the chain said), or
/// an instance member other than a setter, past the type's own after `super.`.
pub(crate) fn dart_link_declared(
    value: &DartValue,
    link: &DartChainLink,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    if value.is_static {
        let owner = dart_owner_of(value);
        return dart_static_member(&value.type_name, &link.name, r, ctx, memo, owner.as_deref()).is_some();
    }
    let not_setter = |n: &shared_model::Node| !is_dart_setter(n, ctx, memo);
    dart_member_of(&value.type_name, &link.name, r, ctx, memo, &not_setter, u32::from(value.via_super)).is_some()
}
