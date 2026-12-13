//! `dart_call_result`: what calling a Dart value of a type returns.

use resolve_dart_members::{dart_member_of, dart_return_type, is_dart_getter};
use crate::dart_value::DartValue;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// What calling a value of `type_name` returns (fork `dartCallResult`, `name-matcher.ts:5835-5839`): the declared
/// return type of the `call` method its lineage declares (a getter named `call` is no call), with `type_args`; `None`
/// when no `call` method or no return type is found.
pub(crate) fn dart_call_result(
    type_name: &str,
    type_args: &[String],
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<DartValue> {
    let not_getter = |n: &Node| !is_dart_getter(n, ctx, memo);
    let (call, _) = dart_member_of(type_name, "call", r, ctx, memo, &not_getter, 0)?;
    dart_return_type(&call, type_args, ctx, memo).map(|type_name| DartValue { type_name, ..DartValue::default() })
}
