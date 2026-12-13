//! `match_go_asserted_call`: a Go method called through a type assertion.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, ReferenceKind};

use resolve_go_syntax::{GoChainLinkKind, go_chain_links};
use resolve_go_types::{go_method_on_type, go_written_type};
use resolve_base_text::is_ascii_identifier;
use resolve_go_memo::GoMemo;

/// How many lines past a call's first its chain is read on (fork `GO_CHAIN_LINES`, name-matcher.ts:26615);
/// `match_go_indexed_call` reads the same window.
pub(crate) const GO_CHAIN_LINES: usize = 30;

/// A Go call made through a type assertion (`srv.(KVServer).Range(ctx, in)`, `c.Reader.(*pipe).Close()`), which
/// arrives by its bare name at the column its receiver expression starts (fork `matchGoAssertedCall`,
/// `src/resolution/name-matcher.ts:26050-26068`): the method of the asserted type Go finds (`go_written_type`), its
/// own or one its interface declares or embedding promotes, at 0.9 'instance-method'. `Some(None)` (the fork's null)
/// for any other asserted type, an outside one (`http.Flusher`) or one `go_written_type` can't tell: the call links
/// nothing. `None` (the fork's undefined) for a reference that is no Go call by a plain name, or a call not made
/// through an assertion.
pub fn match_go_asserted_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Option<ResolvedRef>> {
    let name = r.reference_name.as_str();
    if r.language != Language::Go || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || !is_ascii_identifier(name) {
        return None;
    }
    let asserted = go_asserted_type(r, go, ctx)?;
    Some(match go_written_type(&asserted, r, ctx, go) {
        Some(Some(t)) => {
            go_method_on_type(&t.name, name, r, ctx, go, Some(&t.dir), 0.9, ResolvedBy::InstanceMethod, 0)
        }
        _ => None,
    })
}

/// The type `r`'s receiver is asserted to, as written (`KVServer`, `*pipe`, `storage.Store`), read from the raw
/// lines (fork `goAssertedType`, name-matcher.ts:26614-26641): the chain read from the column, over the call's line
/// and the 30 after it, has a `.name(…)` link right after an assertion. The first such link is taken: two links of one
/// name after assertions (`x.(*T).Get().y.(*U).Get()`) both give the first's type (matches fork
/// name-matcher.ts:26636). `None` when the line has no `.(` from the column and no chain going on past it, or no link
/// of the name follows an assertion.
fn go_asserted_type(r: &UnresolvedRef, go: &GoMemo, ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = go.packages.lines(ctx, &r.file_path)?;
    let first = usize::try_from(r.line).ok()?.checked_sub(1)?;
    let line = lines.get(first)?;
    let column = usize::try_from(r.column).ok()?;
    if column >= line.len() {
        return None;
    }
    // Most calls through an expression assert nothing: no `.(` after the column, nor a chain that goes on past the
    // line.
    if !line.get(column..).is_some_and(|rest| rest.contains(".(")) && !line.trim_end().ends_with('.') {
        return None;
    }
    let window = lines[first..lines.len().min(first + GO_CHAIN_LINES + 1)].join("\n");
    let (links, _) = go_chain_links(&window, column, false);
    (1..links.len().saturating_sub(1))
        .find(|&k| {
            links[k - 1].kind == GoChainLinkKind::Assert
                && links[k].kind == GoChainLinkKind::Select
                && links[k].text == r.reference_name
                && links[k + 1].kind == GoChainLinkKind::Call
        })
        .map(|k| links[k - 1].text.clone())
}
