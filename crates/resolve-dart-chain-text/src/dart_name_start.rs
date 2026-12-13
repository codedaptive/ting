//! `dart_name_start`: where a Dart reference's name starts in its file's code.

use ::resolve_base::types::UnresolvedRef;

use crate::dart_code::DartCode;
use ::resolve_base::source_text::rust_byte_column;

/// The byte offset in `code` where the reference's name starts (fork `dartNameStart`, `name-matcher.ts:5557-5567`).
/// Its column (UTF-16 units, converted to bytes on its line) sits on the name or just past it; where the name is at
/// neither, its first occurrence on the line stands in, a longer word holding it included, as the fork's `indexOf`
/// finds it. `None` for a line the code does not have, or a line without the name.
pub fn dart_name_start(r: &UnresolvedRef, code: &DartCode) -> Option<usize> {
    let line_index = usize::try_from(r.line).ok()?.checked_sub(1)?;
    let from = *code.line_starts.get(line_index)?;
    let to = code.line_starts.get(line_index + 1).copied().unwrap_or(code.text.len());
    let line = &code.text[from..to];
    let name = r.reference_name.as_str();
    let column = rust_byte_column(line, r.column);
    let at = |start: usize| line.get(start..).is_some_and(|rest| rest.starts_with(name));
    let start = if at(column) {
        column
    } else if column >= name.len() && at(column - name.len()) {
        column - name.len()
    } else {
        line.find(name)?
    };
    Some(from + start)
}
