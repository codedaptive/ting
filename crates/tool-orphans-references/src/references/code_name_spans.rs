//! `code_name_spans`: every place a name is written in code inside a span of lines (server spec rule 59, an edge
//! recorded with no line).

use super::comment_lang::comment_lang;
use super::find_ident::find_ident;
use super::utf16_len::utf16_len;
use strip_comments_rust::blank_rust_code;
use strip_comments_strings::blank_string_contents;
use strip_comments_languages::strip_comments_for_regex;

/// Each whole-identifier occurrence of `name` in `source`, a file of `language`, on lines `lines.0..=lines.1`
/// (1-based), as `(line, col, end_col)` with UTF-16 columns, in order. Occurrences inside a comment or a string are
/// left out: Rust is read with `blank_rust_code`; any other language has its comments blanked when `comment_lang`
/// knows it, then its string contents (`blank_string_contents`). Lines split at `\n`, as the index counts them.
pub fn code_name_spans(source: &str, language: &str, lines: (u32, u32), name: &str) -> Vec<(u32, u32, u32)> {
    let code = if language == "rust" {
        blank_rust_code(source)
    } else {
        let stripped = comment_lang(language).map(|lang| strip_comments_for_regex(source, lang));
        blank_string_contents(stripped.as_deref().unwrap_or(source), None)
    };
    let mut spans = Vec::new();
    for ((original, blanked), line) in source.split('\n').zip(code.split('\n')).zip(1u32..) {
        if line > lines.1 {
            break;
        }
        if line < lines.0 {
            continue;
        }
        let mut from = 0;
        while let Some(at) = find_ident(blanked, name, from) {
            let col = utf16_len(&original[..at]);
            spans.push((line, col, col + utf16_len(name)));
            from = at + name.len();
        }
    }
    spans
}
