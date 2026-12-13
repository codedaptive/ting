//! `is_js_super_call_site`: whether a TS/JS call is written on `super` where it starts (fork `isJsSuperCallSite`,
//! `js-super-calls.ts:36-43`).

use crate::is_js_super_call_language::is_js_super_call_language;
use ::resolve_base::source_text::is_js_word_char;
use ::resolve_base::source_text::is_plain_identifier;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

/// Whether `r`'s line, from its column on, is `super.name` with the member on that line or one of the next two.
/// `None` when the line cannot be read.
fn written_on_super(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<bool> {
    let lines = file_lines(ctx, &r.file_path)?;
    let first = usize::try_from(r.line).ok()?.checked_sub(1)?;
    let line = lines.get(first)?;
    let column = rust_byte_column(line, r.column);
    if !line[column..].starts_with("super") {
        return Some(false);
    }
    let written = cached_regex(&format!(r"^super\s*\.\s*{}", regex::escape(&r.reference_name)))?;
    let on = |text: &str| written.find(text).is_some_and(|m| !text[m.end()..].starts_with(is_js_word_char));
    Some(on(&line[column..]) || on(&lines[first..lines.len().min(first + 3)].join("\n")[column..]))
}

/// Whether the call `r` records is written `super.name` where it starts (its column read as UTF-16 units, through
/// `rust_byte_column`), the member on that line or one of the next two: a `calls` reference to a plain identifier in
/// a super-call language (`is_js_super_call_language`: TypeScript, TSX, JavaScript or JSX) only. Only the call's own
/// position counts, so a `this.run()` on a line that also calls `super.other()` is not one.
pub fn is_js_super_call_site(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && is_js_super_call_language(r.language)
        && is_plain_identifier(&r.reference_name)
        && written_on_super(r, ctx) == Some(true)
}
