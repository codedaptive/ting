//! `match_go_chained_call`: a Go method called on a receiver the extractor keeps no name for.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, ReferenceKind};

use resolve_go_syntax::{GoChainLinkKind, go_chain_links};
use resolve_go_values::{go_method_on_element, go_receiver_chain_type};
use resolve_base_text::{is_ascii_identifier, is_word_byte};
use resolve_go_memo::GoMemo;

/// How many characters after the name are read for the `(` that makes it a call written at its own name (the fork's
/// `code.slice(at + name.length, at + name.length + 16)`).
const OPENER_WINDOW: usize = 16;

/// A Go call that arrives by its bare name at the column its chain starts (fork `matchGoChainedCall`,
/// `src/resolution/name-matcher.ts:26939-26961`): a fluent chain's later link (`NewRouter().With(mw).Get()`), a call
/// on a call's result (`r.Context().Value()`), on a composite literal or on a field three links deep. The chain is
/// read from the file's blanked code (`go_chain_links`, composite literals included), and the last `.name(…)` link
/// is the call: the receiver its earlier links spell is typed (`go_receiver_chain_type`), and the answer is the
/// method Go selects on that type (`go_method_on_element`). `Some(None)` (the fork's null) when the receiver can't
/// be typed, is of a type from outside the project, or has no such method. `None` (the fork's undefined) for a
/// reference that is no Go call by a plain name, a file the scope index can't read, a column inside a name, a call
/// written at its own name (`F()`, a function's), or a chain with no later link of that name.
pub fn match_go_chained_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<ResolvedRef>> {
    let name = r.reference_name.as_str();
    if r.language != Language::Go || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || !is_ascii_identifier(name) {
        return None;
    }
    let index = go.scopes.index(ctx, &r.file_path)?;
    let code = index.code.as_str();
    let line_start = usize::try_from(r.line)
        .ok()
        .and_then(|l| index.line_starts.get(l.checked_sub(1)?).copied())
        .unwrap_or(code.len());
    let at = line_start + usize::try_from(r.column).ok()?;
    let bytes = code.as_bytes();
    if at > 0 && bytes.get(at - 1).is_some_and(|&c| is_word_byte(c)) {
        return None;
    }
    if code.get(at..).is_some_and(|rest| calls_itself(rest, name)) {
        return None;
    }
    // Every call of a chain shares its column; a first link the extractor names arrives under that name, so a bare
    // one of the same name is a later link: the last `.name(…)` is read.
    let (links, _) = go_chain_links(code, at, true);
    let k = (1..links.len().saturating_sub(1)).rev().find(|&i| {
        links[i].kind == GoChainLinkKind::Select && links[i].text == name && links[i + 1].kind == GoChainLinkKind::Call
    })?;
    let paren = bytes.get(at) == Some(&b'(');
    let receiver = go_receiver_chain_type(&links[..k], paren, at, &r.file_path, Some(&index), ctx, go, 0, 0);
    Some(match receiver {
        Some(Some(t)) => go_method_on_element(&t, r, ctx, go).flatten(),
        _ => None,
    })
}

/// Whether `rest` starts with `name` and then, within the next 16 characters, whitespace and a `(`.
fn calls_itself(rest: &str, name: &str) -> bool {
    rest.strip_prefix(name)
        .is_some_and(|after| after.chars().take(OPENER_WINDOW).find(|c| !c.is_whitespace()) == Some('('))
}
