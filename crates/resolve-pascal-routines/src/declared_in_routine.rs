//! `declared_in_routine`: whether the routine making a Pascal call declares the called name itself.

use std::sync::OnceLock;

use resolve_base_model::context::{file_lines, ResolutionContext};
use resolve_base_model::types::UnresolvedRef;
use regex::Regex;

use crate::find_word::find_word;
use crate::line_text::line_text;
use crate::routine_header_at::routine_header_at;
use resolve_pascal_outline::PascalMemo;
use resolve_syntax::cached_bytes_regex;

fn noise_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"//.*$|\{[^}]*\}|'[^']*'").expect("literal regex"))
}

/// Whether a line from the call's routine header (see `routine_header_at`) down to the call declares `lower` as a
/// parameter, a local or a nested routine (`function Hash(Item: Pointer; Hasher: THasher)` calling `Hasher(0, Item,
/// 4)`): it mentions the name, and with comments and strings blanked it has `procedure Name`, `function Name`, or
/// the name in a list before a `:` that is not `:=` (the fork's `declaredInRoutine`, pascal-scope.ts:214-233). The
/// mention is found by scanning; the declaration pattern, built from the name, is compiled only for a line that
/// mentions it, and cached by pattern.
pub fn declared_in_routine(lower: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> bool {
    let lines = file_lines(ctx, &r.file_path).unwrap_or_default();
    let from = routine_header_at(&r.file_path, r.line, ctx, memo).max(1);
    let to = r.line.min(u32::try_from(lines.len()).unwrap_or(u32::MAX));
    (from..=to).any(|line| {
        let text = line_text(&lines, line);
        find_word(text, lower, 0).is_some() && declares(&noise_re().replace_all(text, " "), lower)
    })
}

/// The fork's `declares` pattern (pascal-scope.ts:227), with its `:(?!=)` written as `:(?:[^=]|$)`.
fn declares(text: &str, lower: &str) -> bool {
    let name = regex::escape(lower);
    let pattern =
        format!(r"(?i)\b(?:procedure|function)\s+{name}\b|\b{name}\s*(?:,\s*[A-Za-z_]\w*\s*)*:(?:[^=]|$)");
    cached_bytes_regex(&pattern).is_some_and(|re| re.is_match(text.as_bytes()))
}
