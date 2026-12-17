//! `dart_code_of`: a Dart file's blanked code, read once per resolver.

use std::iter::once;
use std::sync::{Arc, PoisonError};

use resolve_base_model::context::ResolutionContext;
use shared_text::posix_normalize;

use crate::blank_dart_code::blank_dart_code;
use resolve_dart_memo::DartCode;
use resolve_name_memo::ExactNameMemo;
use shared_text::is_js_whitespace as is_js_space;

/// The code of the Dart file at `file_path` (fork `dartCodeOf`, `name-matcher.ts:5457-5477`): its source, read
/// through `memo`, with comments and string contents blanked, where each line starts, and the files its `part`
/// directives and its `part of` directive name, joined to its directory and normalized as `path.posix` does. `None`
/// when the file cannot be read. Kept in `memo` per path until `DartMemo::clear`.
pub fn dart_code_of(file_path: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<Arc<DartCode>> {
    if let Some(known) = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).code.get(file_path) {
        return known.clone();
    }
    // `memo.file` is read with the chain memo's lock released: it takes its own.
    let code = memo.file(ctx, file_path).map(|file| Arc::new(code_of(file_path, &file.text)));
    memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).code.insert(file_path.to_owned(), code.clone());
    code
}

/// `source` read as `DartCode`, its paths beside `file_path`.
fn code_of(file_path: &str, source: &str) -> DartCode {
    let text = blank_dart_code(source);
    let line_starts = once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect();
    let dir = file_path.rfind('/').map_or(".", |cut| &file_path[..cut]);
    let sibling = |uri: String| posix_normalize(&format!("{dir}/{uri}"));
    DartCode {
        line_starts,
        parts: directives(source, false).map(sibling).collect(),
        part_of: directives(source, true).next().map(sibling),
        text,
    }
}

/// The URIs of the `part '…';` directives in `source` (`of`: `part of '…';`), as the fork's multiline
/// `/^\s*part\s+['"]([^'"]+)['"]\s*;/gm` and `/^\s*part\s+of\s+['"]([^'"]+)['"]\s*;/m` find them: tried at each line
/// start, a match's end the earliest place the next may start.
fn directives(source: &str, of: bool) -> impl Iterator<Item = String> + '_ {
    let mut from = 0;
    line_starts(source).filter_map(move |at| {
        if at < from {
            return None;
        }
        let (uri, end) = directive_at(source, at, of)?;
        from = end;
        Some(uri)
    })
}

/// Where JavaScript's multiline `^` matches: the start, and after each line terminator (`\n`, `\r`, U+2028, U+2029).
fn line_starts(source: &str) -> impl Iterator<Item = usize> + '_ {
    let after = source
        .char_indices()
        .filter(|&(_, c)| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
        .map(|(at, c)| at + c.len_utf8());
    once(0).chain(after)
}

/// The URI of the directive written from `at` and the offset just past it, when one is.
fn directive_at(source: &str, at: usize, of: bool) -> Option<(String, usize)> {
    let rest = spaces_after(source[at..].trim_start_matches(is_js_space).strip_prefix("part")?)?;
    let rest = if of { spaces_after(rest.strip_prefix("of")?)? } else { rest };
    let rest = rest.strip_prefix(['\'', '"'])?;
    let len = rest.find(['\'', '"']).filter(|&len| len > 0)?;
    let tail = rest[len + 1..].trim_start_matches(is_js_space).strip_prefix(';')?;
    Some((rest[..len].to_owned(), source.len() - tail.len()))
}

/// `text` past the run of whitespace it starts with, when there is one (the fork's `\s+`).
fn spaces_after(text: &str) -> Option<&str> {
    let rest = text.trim_start_matches(is_js_space);
    (rest.len() < text.len()).then_some(rest)
}
