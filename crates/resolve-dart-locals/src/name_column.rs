//! `name_column`: where on its line a reference's name starts.

use resolve_dart_lexer::is_word_char;
use ::resolve_base::source_text::rust_byte_column;

/// The byte offset on `line` where the reference's `name` starts as a whole word (fork `nameColumn`,
/// `dart-local-scope.ts:90-106`). `column` is in UTF-16 units: a Dart call's sits just past the name, a function
/// value's at it; failing both, the whole-word occurrence nearest the column, its distance counted in UTF-16 units as
/// the fork's is, the first of equals. `name` is a plain identifier, so its length in bytes is its length in units.
pub(crate) fn name_column(line: &str, name: &str, column: u32) -> Option<usize> {
    let bytes = line.as_bytes();
    let is_word = |at: usize| {
        bytes[at..].starts_with(name.as_bytes())
            && !at.checked_sub(1).is_some_and(|p| is_word_char(bytes[p]))
            && !bytes.get(at + name.len()).is_some_and(|&c| is_word_char(c))
    };
    let at = rust_byte_column(line, column);
    if is_word(at) {
        return Some(at);
    }
    let before = u32::try_from(name.len()).ok().and_then(|units| column.checked_sub(units));
    if let Some(at) = before.map(|c| rust_byte_column(line, c)).filter(|&at| is_word(at)) {
        return Some(at);
    }
    let target = usize::try_from(column).unwrap_or(usize::MAX);
    let distance = |at: usize| line[..at].encode_utf16().count().abs_diff(target);
    line.match_indices(name)
        .map(|(at, _)| at)
        .filter(|&at| is_word(at))
        .fold(None, |best: Option<usize>, at| if best.is_some_and(|b| distance(b) <= distance(at)) { best } else { Some(at) })
}
