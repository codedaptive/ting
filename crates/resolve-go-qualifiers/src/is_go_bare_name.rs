//! `is_go_bare_name`: whether a Go reference's name is written with no qualifier or receiver.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, ReferenceKind};

use crate::go_ref_line::go_ref_line;
use crate::go_spells_bare::go_spells_bare;
use resolve_base_text::is_ascii_identifier;
use resolve_go_memo::GoMemo;
use resolve_call_syntax::is_receiver_less_at;

// A double-quoted string with its escapes, or a raw string; a compile error blanks nothing.
static STRING_LITERAL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#""(?:[^"\\]|\\.)*"|`[^`]*`"#));

/// Whether `r`'s name is written bare, so Go reads it from `r`'s own package (fork `isGoBareName`,
/// `src/resolution/name-matcher.ts:4472-4493`): a type `Node` (variadic `...Node` too), a composite literal
/// `&Event{}`, a call with no receiver `Walk(v, n)`, a conversion `(*Block)(pb)`, or a route's handler `Index`
/// spelled bare outside the line's strings. Not `parser.Node`, nor a name reached through a value: a call's column
/// is its expression's, so `x.Get().Value()` sits at `x`. False for another language, a dotted name, or a line the
/// file lacks.
pub fn is_go_bare_name(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &GoMemo) -> bool {
    let name = r.reference_name.as_str();
    if r.language != Language::Go || !is_ascii_identifier(name) {
        return false;
    }
    let Some((line, at)) = go_ref_line(r, ctx, &memo.packages) else {
        return false;
    };
    let rest = &line[at..];
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) {
        return is_receiver_less_at(&line, at, name, Language::Go) || is_parenthesized_conversion(rest, name);
    }
    if rest.starts_with(name) {
        let before = line[..at].trim_end();
        return !before.ends_with('.') || before.ends_with("...");
    }
    let code = STRING_LITERAL.as_ref().map_or_else(
        |_| line.clone(),
        |strings| strings.replace_all(&line, |c: &regex::Captures| " ".repeat(c[0].len())).into_owned(),
    );
    go_spells_bare(&code, name)
}

/// A conversion's parenthesized type at the call's column: `(*Block)(pb)`, `( Block )(pb)` (fork
/// `src/resolution/name-matcher.ts:4481-4483`).
fn is_parenthesized_conversion(rest: &str, name: &str) -> bool {
    let Some(inner) = rest.strip_prefix('(') else {
        return false;
    };
    let inner = inner.trim_start();
    let inner = inner.strip_prefix('*').unwrap_or(inner).trim_start();
    inner
        .strip_prefix(name)
        .and_then(|tail| tail.trim_start().strip_prefix(')'))
        .is_some_and(|tail| tail.trim_start().starts_with('('))
}
