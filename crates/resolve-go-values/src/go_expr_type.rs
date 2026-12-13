//! `go_expr_type`: the type of a Go expression.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_scope::GoScopeIndex;
use resolve_go_syntax::{GoChainLinkKind, go_chain_links, go_closing_bracket, go_type_text_end, is_go_type_literal};
use resolve_go_types::{GoTypeText, go_named_type_decls};
use resolve_go_memo::GoMemo;
use crate::go_builtin_call_type::go_builtin_call_type;
use crate::go_receiver_chain_type::go_receiver_chain_type;
use resolve_go_specs::{GO_VALUE_DEPTH, GoTyped, go_type_text_at};

/// `pkg.Name` (fork line 27420).
static QUALIFIED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*\.[A-Za-z_][A-Za-z0-9_]*$").ok());

/// The type of the Go expression `expr` written at byte `at` of `file`, which `index` reads; at package level (no
/// `index`) no local is seen (fork `goExprType`, `src/resolution/name-matcher.ts:27367-27429`). `&x` is a pointer to
/// x's type and `*p` what p points to; `make`, `new` and `append` give their type or their first argument's; a
/// composite literal `T{…}` is a T, and so is a conversion `T(x)` when T is a type; anything else is read as a chain
/// of names, fields, elements, assertions and calls (`go_receiver_chain_type`). With `result` above 0, only a call's
/// result `result` is wanted: `v, ok := m[k]` is no call's.
#[allow(clippy::too_many_arguments)]
pub(crate) fn go_expr_type(
    expr: &str,
    at: usize,
    file: &str,
    index: Option<&GoScopeIndex>,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
    result: usize,
) -> GoTyped {
    let s = expr.trim();
    if s.is_empty() || depth > GO_VALUE_DEPTH {
        return None;
    }
    let chain = |result: usize| {
        let (links, end) = go_chain_links(s, 0, true);
        let called = result == 0 || links.last().is_some_and(|l| l.kind == GoChainLinkKind::Call);
        if end != s.len() || !called {
            return None;
        }
        go_receiver_chain_type(&links, s.starts_with('('), at, file, index, ctx, go, depth + 1, result)
    };
    if result > 0 {
        return if s.ends_with(')') { chain(result) } else { None };
    }
    if let Some(operand) = s.strip_prefix('&') {
        let t = go_expr_type(operand, at, file, index, ctx, go, depth + 1, 0);
        return t.map(|t| t.map(|t| GoTypeText { text: format!("*{}", t.text), ..t }));
    }
    if let Some(operand) = s.strip_prefix('*') {
        return match go_expr_type(operand, at, file, index, ctx, go, depth + 1, 0) {
            Some(Some(t)) => {
                t.text.strip_prefix('*').map(|text| Some(GoTypeText { text: text.to_string(), ..t.clone() }))
            }
            other => other,
        };
    }
    if let Some(builtin) = go_builtin_call_type(s, at, file, index, ctx, go, depth) {
        return builtin;
    }
    // A composite literal `T{…}`, or a conversion `T(x)`.
    if let Some(type_end) = go_type_text_end(s, 0).filter(|&end| end > 0) {
        let j = type_end + s[type_end..].bytes().take_while(|&c| c == b' ' || c == b'\t').count();
        let open = s.as_bytes().get(j).copied();
        if matches!(open, Some(b'{' | b'(')) && go_closing_bracket(s, j) == Some(s.len() - 1) {
            let t = go_type_text_at(&s[..type_end], file, at, index, ctx, go);
            if open == Some(b'{') || is_go_type_literal(&t.text) {
                return Some(Some(t));
            }
            // `T(x)` is a conversion only when T is a type. A name from a package outside the project, type or
            // function, gives a value of an outside type; any other call is read as a call below.
            match go_named_type_decls(&t, ctx, go) {
                Some(Some(_)) => return Some(Some(t)),
                Some(None) if QUALIFIED.as_ref().is_some_and(|re| re.is_match(&t.text)) => return Some(None),
                _ => {}
            }
        }
    }
    chain(0)
}
