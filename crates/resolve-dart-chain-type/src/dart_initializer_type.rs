//! `dart_initializer_type`: what the Dart expression an initializer starts evaluates to.

use resolve_dart_chain_text::dart_type_arguments_end;
use resolve_dart_lexer::is_word_char;
use crate::dart_expression_value::dart_expression_value;
use resolve_name_memo::ExactNameMemo;
use shared_text::is_js_whitespace as is_js_space;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// How far an initializer is read for where its statement ends, in bytes (the fork's 4000 UTF-16 units, the same on
/// ASCII): a provider's initializer can hold a long closure.
const REACH: usize = 4000;

/// The type of the Dart expression starting at byte `from` of `text` (fork `dartInitializerType`,
/// `name-matcher.ts:6082-6105`), read back from where it ends: the first `;` or `,` outside brackets, or the bracket
/// closing the one it sits in. A type argument list's commas end nothing
/// (`AsyncNotifierProvider.family<A, B, C>(…)`). `None` for an empty expression or one that types as no instance.
pub(crate) fn dart_initializer_type(
    text: &str,
    from: usize,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<String> {
    let bytes = text.as_bytes();
    let mut nest = 0usize;
    let mut k = from;
    // The reach is extended to the end of a character it cuts, so the expression is a whole slice of the text.
    while k < bytes.len() && (k - from < REACH || !text.is_char_boundary(k)) {
        let ch = bytes[k];
        if ch == b'<' && k > 0 && is_word_char(bytes[k - 1]) {
            if let Some(close) = dart_type_arguments_end(text, k) {
                k = close + 1;
                continue;
            }
        }
        match ch {
            b'(' | b'[' | b'{' => nest += 1,
            b')' | b']' | b'}' if nest == 0 => break,
            b')' | b']' | b'}' => nest -= 1,
            b';' | b',' if nest == 0 => break,
            _ => {}
        }
        k += 1;
    }
    let len = text.get(from..k)?.trim_end_matches(is_js_space).len();
    if len == 0 {
        return None;
    }
    dart_expression_value(text, from + len - 1, r, ctx, memo, depth).map(|v| v.type_name)
}
