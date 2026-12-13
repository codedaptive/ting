//! `match_go_indexed_call`: a Go method called on an indexed element.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, ReferenceKind};

use crate::match_go_asserted_call::GO_CHAIN_LINES;
use resolve_go_syntax::{GoChainLink, GoChainLinkKind, go_chain_links};
use resolve_go_values::{go_method_on_element, go_receiver_chain_type};
use resolve_base_text::{is_ascii_identifier, is_word_byte};
use resolve_go_memo::GoMemo;

/// A Go call on an indexed element (`schemas[ix].ValidateBytes(data)`, deepcopy's `(*in)[i].DeepCopyInto(…)`),
/// which arrives by its bare name at the column its receiver expression starts (fork `matchGoIndexedCall`,
/// `src/resolution/name-matcher.ts:26860-26917`): the receiver is typed (`go_receiver_chain_type`) and the answer is
/// the method Go selects on the element type (`go_method_on_element`), at 0.9 'instance-method'. `Some(None)` (the
/// fork's null) for an element type with no such project method: one from outside the project, a predeclared one, a
/// type literal. `None` (the fork's undefined) for a reference that is no Go call by a plain name, a line with no
/// `].` from the column, a column inside a name, a call written at its own name, a chain whose first `.name(…)` link
/// does not follow an index, a file the scope index can't read, or a receiver that can't be typed (a call's result,
/// a type parameter).
pub fn match_go_indexed_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<ResolvedRef>> {
    let name = r.reference_name.as_str();
    if r.language != Language::Go || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || !is_ascii_identifier(name) {
        return None;
    }
    let lines = go.packages.lines(ctx, &r.file_path)?;
    let first = usize::try_from(r.line).ok()?.checked_sub(1)?;
    let line = lines.get(first)?;
    let column = usize::try_from(r.column).ok()?;
    // The receiver is indexed on the call's own line.
    let rest = line.get(column..).filter(|rest| rest.contains("]."))?;
    // A column inside a name is no expression's start, and a call written at its own name calls a function.
    if column > 0 && line.as_bytes().get(column - 1).is_some_and(|&c| is_word_byte(c)) {
        return None;
    }
    if rest.strip_prefix(name).is_some_and(|after| after.trim_start().starts_with('(')) {
        return None;
    }
    let window = lines[first..lines.len().min(first + GO_CHAIN_LINES + 1)].join("\n");
    call_after_index(&go_chain_links(&window, column, false).0, name)?;
    // Read again from the file with its comments and strings blanked, where the receiver's names are scoped.
    let index = go.scopes.index(ctx, &r.file_path)?;
    let code = index.code.as_str();
    let at = index.line_starts.get(first).copied().unwrap_or(code.len()) + column;
    let links = go_chain_links(code, at, false).0;
    let k = call_after_index(&links, name)?;
    let paren = code.as_bytes().get(at) == Some(&b'(');
    match go_receiver_chain_type(&links[..k], paren, at, &r.file_path, Some(&index), ctx, go, 0, 0)? {
        Some(t) => go_method_on_element(&t, r, ctx, go),
        None => Some(None),
    }
}

/// The chain's first `.name(…)` link, when an index comes right before it. Two calls of one name in a chain
/// (`a[0].Get().b[1].Get()`) share the column, and both are taken for the first (matches fork
/// name-matcher.ts:26901-26904).
fn call_after_index(links: &[GoChainLink], name: &str) -> Option<usize> {
    let k = (1..links.len()).find(|&i| {
        links[i].kind == GoChainLinkKind::Select
            && links[i].text == name
            && links.get(i + 1).is_some_and(|next| next.kind == GoChainLinkKind::Call)
    })?;
    (links[k - 1].kind == GoChainLinkKind::Index).then_some(k)
}
