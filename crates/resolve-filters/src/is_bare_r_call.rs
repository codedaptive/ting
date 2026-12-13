//! `is_bare_r_call`: whether an R call is a plain function call.

use resolve_name_memo::ExactNameMemo;
use resolve_name_memo::ref_line;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// The fork's `[\w.]`: JavaScript's `\w` is ASCII-only.
fn is_r_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.'
}

/// Whether `r` is an R `calls` reference written as a plain function call, `range(x)` or `vars(a)`, not a ggproto or
/// R6 method reached through its object, `obj$m(x)` or `self$m(x)` (fork `isBareRCall`, `name-matcher.ts:4500-4507`).
/// Its name is `^[A-Za-z_.][\w.]*$`; the line's first spelling of it not inside a longer name and followed by `(`
/// (`(?<![\w.])name\s*\(`) must have nothing ending in `$`, `@` or `::` before it, whitespace aside. The fork searches
/// the whole line, not from the reference's column; the line is read through `memo`. False when the file lacks the
/// line or holds no such call.
pub(crate) fn is_bare_r_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let name = r.reference_name.as_str();
    let named = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '.')
        && name.chars().all(is_r_name_char);
    if r.language != Language::R || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || !named {
        return false;
    }
    let Some((line, _)) = ref_line(r, ctx, memo) else {
        return false;
    };
    // Every later spelling that overlaps an earlier one is preceded by a name character, so the non-overlapping
    // matches hold the fork's first one.
    let call = line.match_indices(name).map(|(at, _)| at).find(|&at| {
        !line[..at].chars().next_back().is_some_and(is_r_name_char)
            && line[at + name.len()..].trim_start().starts_with('(')
    });
    call.is_some_and(|at| {
        let before = line[..at].trim_end();
        !(before.ends_with(['$', '@']) || before.ends_with("::"))
    })
}
