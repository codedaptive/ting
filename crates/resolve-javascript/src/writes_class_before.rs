//! `writes_class_before`: whether a `class` is written between a member's start and a call in it.

use crate::js_words::js_words;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use ::strip_comments_strings::blank_string_contents;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

/// Whether `text` writes the word `class` not after a `.` (the fork's `(?<![\w$.])class(?![\w$])`).
fn writes_class(text: &str) -> bool {
    js_words(text).into_iter().any(|(at, word)| word == "class" && !text[..at].ends_with('.'))
}

/// Whether a `class` is written between where `member` starts and the call `r`, outside comments and strings (fork
/// `writesClassBefore`, `js-super-calls.ts:89-105`): a class expression's methods have no nodes, so a call in one is
/// recorded from the member around it (`make() { return class extends Other { run() { super.run(); } }; }`), and its
/// `super` is that class's. Columns are UTF-16 units, read through `rust_byte_column`.
pub(crate) fn writes_class_before(member: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let Some(lines) = file_lines(ctx, &r.file_path) else {
        return false;
    };
    if member.start_line > r.line {
        return false;
    }
    let first = member.start_line.saturating_sub(1) as usize;
    let end = lines.len().min(r.line as usize);
    let Some(span) = lines.get(first..end).filter(|s| !s.is_empty()) else {
        return false;
    };
    let mut span = span.to_vec();
    let last = span.len() - 1;
    let cut = rust_byte_column(&span[last], r.column);
    span[last].truncate(cut);
    let from_column = if member.start_line == r.line { member.start_column.min(r.column) } else { member.start_column };
    let from = rust_byte_column(&span[0], from_column);
    span[0].drain(..from);
    let text = span.join("\n");
    writes_class(&text)
        && writes_class(&blank_string_contents(&strip_comments_for_regex(&text, CommentLang::JavaScript), None))
}
