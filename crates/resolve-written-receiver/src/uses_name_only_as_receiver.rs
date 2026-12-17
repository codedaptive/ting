//! `uses_name_only_as_receiver`: whether a JS/TS file writes a name only as a receiver (fork
//! `name-matcher.ts:4387-4406`).

use shared_text::is_js_whitespace as is_js_space;
use resolve_base_model::context::ResolutionContext;
use resolve_base_text::is_js_word_char;
use ::strip_comments_strings::blank_string_contents;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

/// The fork's `/\btypeof\s+$/` on the 16 UTF-16 units before an occurrence (`:4402`). Its `\b` is against ASCII
/// `\w`, which has no `$`, so `$typeof self` counts.
fn follows_typeof(before: &str) -> bool {
    let mut units = 0;
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| {
            units += c.len_utf16();
            units <= 16
        })
        .last()
        .map_or(before.len(), |(at, _)| at);
    let window = &before[start..];
    let trimmed = window.trim_end_matches(is_js_space);
    trimmed.len() < window.len()
        && trimmed
            .strip_suffix("typeof")
            .is_some_and(|rest| !rest.chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_'))
}

/// Whether the occurrence of a name ending at `end` is written as a receiver: after any whitespace, a `.` not
/// followed by another `.`, a `[`, or a `?.` (`:4399-4401`).
fn is_receiver_at(code: &str, end: usize) -> bool {
    let mut rest = code[end..].trim_start_matches(is_js_space).chars();
    match (rest.next(), rest.next()) {
        (Some('.'), next) => next != Some('.'),
        (Some('['), _) => true,
        (Some('?'), Some('.')) => true,
        _ => false,
    }
}

/// Whether the JS/TS file at `file_path` writes `name` only as a receiver (`document.x`, `self?.close()`,
/// `localStorage['k']`) or after `typeof`, read with comments and string contents blanked; a property of the same
/// name (`x.document`, `x.#self`) is no mention. Any other mention (a declaration, a parameter, an import, an
/// argument) answers false. A file with no mention, or one the context cannot read, answers true, as the fork's
/// loop does. The fork keeps a per-context memo of these answers (`RECEIVER_ONLY_NAMES`, :4375); it is a cache
/// that changes no answer, and this is called only for a self-target candidate whose receiver ends in `self`, so
/// none is kept here.
pub(crate) fn uses_name_only_as_receiver(name: &str, file_path: &str, ctx: &dyn ResolutionContext) -> bool {
    let source = ctx.read_file(file_path).unwrap_or_default();
    let code = blank_string_contents(&strip_comments_for_regex(&source, CommentLang::TypeScript), None);
    let step = name.chars().next().map_or(1, char::len_utf8);
    let mut from = 0;
    while let Some(at) = code.get(from..).and_then(|rest| rest.find(name)).map(|found| from + found) {
        from = at + step;
        let end = at + name.len();
        let named_before = code[..at].chars().next_back().is_some_and(|c| is_js_word_char(c) || c == '.' || c == '#');
        if named_before || code[end..].chars().next().is_some_and(is_js_word_char) {
            continue;
        }
        if !is_receiver_at(&code, end) && !follows_typeof(&code[..at]) {
            return false;
        }
    }
    true
}
