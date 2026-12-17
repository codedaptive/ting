//! `type_dart_paren`: what a parenthesized Dart chain head evaluates to.

use std::sync::LazyLock;

use regex::Regex;

use resolve_dart_locals::dart_code_of;
use resolve_dart_chain_text::{DartChainHead, dart_simple_type_name};
use crate::dart_expression_value::dart_expression_value;
use crate::dart_value::DartValue;
use resolve_name_memo::ExactNameMemo;
use shared_text::is_js_whitespace as is_js_space;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// A cast ending the parentheses, `x as p.Foo<T>?` (fork `name-matcher.ts:5719`); `\w` is ASCII, as the fork's is.
static CAST: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)as\s+((?:[A-Za-z_$][0-9A-Za-z_$]*\.)?[A-Za-z_$][0-9A-Za-z_$]*)\s*(?:<[^()]*>)?\s*\??\s*$").ok()
});

/// What the parenthesized head evaluates to (fork `typeDartParen`, `name-matcher.ts:5715-5727`): `(x as Foo)` is a
/// Foo; any other is what its last operand is, `(a ?? Todo(…))` a Todo. `None` for a head that is no parenthesized
/// expression, or a file the resolver cannot read.
pub(crate) fn type_dart_paren(
    head: &DartChainHead,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<DartValue> {
    let DartChainHead::Paren { open, close } = *head else {
        return None;
    };
    let code = dart_code_of(&r.file_path, ctx, memo)?;
    let inner = code.text.get(open + 1..close)?;
    if let Some(cast) = CAST.as_ref()?.captures(inner) {
        return dart_simple_type_name(&cast[1]).map(|type_name| DartValue { type_name, ..DartValue::default() });
    }
    // The last character before the `)`, or the `(` itself for empty parentheses, as the fork's walk stops there.
    let end = open + inner.trim_end_matches(is_js_space).len();
    dart_expression_value(&code.text, end, r, ctx, memo, depth)
}
