//! `go_declared_value_type`: the type a Go local declaration gives its name.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_scope::{GoScopeIndex, go_statement_end};
use resolve_go_declarations::{GoDecl, GoDeclKind, go_window};
use resolve_go_syntax::{go_header_value_end, go_split_top_level};
use resolve_go_memo::GoMemo;
use resolve_go_specs::{GoTyped, go_element_of, go_type_text_at};
use crate::go_expr_type::go_expr_type;

/// A `range` clause (fork line 27441).
static RANGE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*range(?-u:\b)").ok());

/// The type the Go declaration `decl` in `file`, which `index` reads, gives the name it declares: the type of the
/// value it is given, or else the type it writes, read where the declaration is (fork `goDeclaredValueType`,
/// `src/resolution/name-matcher.ts:27431-27457`). `for k, v := range xs` gives v an element of xs; `v, ok :=
/// m[key]` and `v, ok := x.(T)` give v the one value's type; `c, err := f()` and `_, cli := newClient(…)` give each
/// name the call's result in its place; a variadic `xs ...T` is a `[]T`.
pub fn go_declared_value_type(
    decl: &GoDecl,
    file: &str,
    index: &GoScopeIndex,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
) -> GoTyped {
    let Some(value) = decl.value else {
        let written = decl.type_.as_deref()?;
        let written = written.strip_prefix("...").map_or_else(|| written.to_string(), |t| format!("[]{t}"));
        return Some(Some(go_type_text_at(&written, file, decl.at, Some(index), ctx, go)));
    };
    let (k, n) = (value.k, value.n);
    let code = &index.code;
    let end = match decl.kind {
        GoDeclKind::Header => go_header_value_end(code, value.at),
        _ => go_statement_end(code, value.at),
    };
    let rhs = go_window(code, value.at, end);
    let read = |expr: &str, result: usize| go_expr_type(expr, decl.at, file, Some(index), ctx, go, depth + 1, result);
    if let Some(ranged) = RANGE.as_ref().and_then(|re| re.find(rhs)) {
        if k != 1 || n != 2 {
            return None;
        }
        return go_element_of(read(&rhs[ranged.end()..], 0), ctx, go, depth + 1);
    }
    let values = go_split_top_level(rhs, ",");
    let ends_closed = rhs.trim_end().ends_with([']', ')']);
    if values.len() == n {
        return values.get(k).and_then(|v| read(v, 0));
    }
    if values.len() == 1 && n == 2 && k == 0 && ends_closed {
        return read(rhs, 0);
    }
    if values.len() == 1 && n > 1 && rhs.trim_end().ends_with(')') {
        return read(rhs, k);
    }
    None
}
