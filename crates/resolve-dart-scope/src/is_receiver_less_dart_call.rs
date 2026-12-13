//! `is_receiver_less_dart_call`: is a bare Dart call really written without a receiver?

use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;

/// Where the name starts on `line`: at the column, or just before it (a Dart ref's column sits just past the name),
/// else its first occurrence. Columns are UTF-16 units, as the fork's string indexes are.
fn name_start(line: &str, name: &str, column: u32) -> Option<usize> {
    let at = rust_byte_column(line, column);
    if line[at..].starts_with(name) {
        return Some(at);
    }
    let before = u32::try_from(name.encode_utf16().count())
        .ok()
        .and_then(|units| column.checked_sub(units))
        .map(|c| rust_byte_column(line, c));
    before.filter(|&b| line[b..].starts_with(name)).or_else(|| line.find(name))
}

/// Whether a bare Dart reference is receiver-less at its site (fork `isReceiverLessDartCall`,
/// `name-matcher.ts:5347-5358`). The extractor keeps one receiver level, so the later links of a chain,
/// `LoginState().withEmail(e).withPassword(p)`, arrive as bare names; their line still shows `.withPassword(`. A
/// spread's `...items()` is no receiver. An unreadable line, or one without the name, counts as receiver-less. The
/// file is read through `memo`, once per resolver.
pub(crate) fn is_receiver_less_dart_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let file = memo.file(ctx, &r.file_path);
    let Some(line) = file.as_ref().zip((r.line as usize).checked_sub(1)).and_then(|(f, index)| f.lines.get(index)) else {
        return true;
    };
    let Some(start) = name_start(line, &r.reference_name, r.column) else {
        return true;
    };
    let before = line[..start].trim_end();
    let Some(head) = before.strip_suffix('.') else {
        return true;
    };
    // `...` not preceded by a fourth dot: a spread.
    head.strip_suffix("..").is_some_and(|rest| !rest.ends_with('.'))
}
