//! `go_builtin_call_type`: the type a call of Go's `make`, `new` or `append` gives.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_scope::GoScopeIndex;
use resolve_go_syntax::{go_closing_bracket, go_split_top_level};
use resolve_go_memo::GoMemo;
use crate::go_expr_type::go_expr_type;
use resolve_go_specs::{GoTyped, go_type_text_at};

/// `make(`, `new(`, `append(` (fork line 27397).
static BUILTIN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^(make|new|append)\s*\(").ok());

/// The type the trimmed Go expression `s`, written at byte `at` of `file`, gives when it is a call of a builtin that
/// hands back its argument's type: `make(T, …)` a T, `new(T)` a `*T`, `append(xs, …)` the type of xs (fork
/// `goExprType`, `src/resolution/name-matcher.ts:27396-27406`). `None` when `s` is no such call; `Some(None)`, a
/// type that can't be read, for one whose brackets close before its end or hold nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) fn go_builtin_call_type(
    s: &str,
    at: usize,
    file: &str,
    index: Option<&GoScopeIndex>,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
) -> Option<GoTyped> {
    let builtin = BUILTIN.as_ref()?.captures(s)?;
    let open = builtin.get(0)?.end() - 1;
    if go_closing_bracket(s, open) != Some(s.len() - 1) {
        return Some(None);
    }
    let first = go_split_top_level(&s[open + 1..s.len() - 1], ",").first().map_or("", |f| f.trim());
    if first.is_empty() {
        return Some(None);
    }
    Some(match &builtin[1] {
        "make" => Some(Some(go_type_text_at(first, file, at, index, ctx, go))),
        "new" => Some(Some(go_type_text_at(&format!("*{first}"), file, at, index, ctx, go))),
        _ => go_expr_type(first, at, file, index, ctx, go, depth + 1, 0),
    })
}
