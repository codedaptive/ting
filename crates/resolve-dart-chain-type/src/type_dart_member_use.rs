//! `type_dart_member_use`: what using a Dart member in a chain makes.

use resolve_dart_chain_text::DartChainLink;
use resolve_dart_members::{dart_return_type, is_dart_getter};
use crate::dart_call_result::dart_call_result;
use crate::dart_value::DartValue;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// What `link` makes of `member` (fork `typeDartMemberUse`, `name-matcher.ts:5825-5832`): a getter read is its declared
/// return type, and a getter called is that value called (`dart_call_result`); a method called is its declared return
/// type, with the link's type arguments; a method named without a call is a tear-off, a function, not its result, so
/// `None`.
pub(crate) fn type_dart_member_use(
    member: &Node,
    link: &DartChainLink,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<DartValue> {
    let getter = is_dart_getter(member, ctx, memo);
    let type_name = dart_return_type(member, if getter { &[] } else { &link.type_args }, ctx, memo)?;
    if getter && link.call {
        return dart_call_result(&type_name, &link.type_args, r, ctx, memo);
    }
    (getter || link.call).then_some(DartValue { type_name, ..DartValue::default() })
}
