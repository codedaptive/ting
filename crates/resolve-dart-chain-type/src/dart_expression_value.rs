//! `dart_expression_value`: the value of the Dart expression ending at a byte.

use resolve_dart_chain_text::{DartChainHead, read_dart_chain};
use crate::dart_value::DartValue;
use crate::type_dart_chain::type_dart_chain;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The value of the Dart expression whose last character is at byte `end` of `text` (fork `dartExpressionValue`,
/// `name-matcher.ts:5730-5735`), typed one level deeper: an instance, never a type, and never an awaited one (what a
/// future completes with is not what the chain says).
pub(crate) fn dart_expression_value(
    text: &str,
    end: usize,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<DartValue> {
    let chain = read_dart_chain(text, end)?;
    if matches!(&chain.head, DartChainHead::Name { keyword, .. } if keyword == "await") {
        return None;
    }
    type_dart_chain(&chain, r, ctx, memo, depth + 1).filter(|v| !v.is_static)
}
