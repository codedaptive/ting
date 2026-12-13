//! `dart_import_prefix_of`: the import prefix a Dart type name is written through.

use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::is_js_word_char;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;

/// Whether `name` stands at byte `at` of `line` as a whole word.
fn is_word_at(line: &str, name: &str, at: usize) -> bool {
    line.get(at..).is_some_and(|rest| rest.starts_with(name))
        && !line[..at].chars().next_back().is_some_and(is_js_word_char)
        && !line[at + name.len()..].chars().next().is_some_and(is_js_word_char)
}

/// The import prefix a Dart type name is written through — the `p` of `p.Report`, `p.Color.red` — or `None` (fork
/// `dartImportPrefixOf`, `name-matcher.ts:5235-5245`). The name starts at the reference's column (UTF-16 units, as
/// the fork's string indexes are); where no whole word is there, the first whole-word occurrence on the line stands
/// in. The prefix is the identifier (`[A-Za-z_$][\w$]*`) right before a `.` that ends the text before the name. The
/// line is read through `memo`.
pub(crate) fn dart_import_prefix_of(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<String> {
    let file = memo.file(ctx, &r.file_path)?;
    let line = file.lines.get((r.line as usize).checked_sub(1)?)?;
    let name = r.reference_name.as_str();
    let at = rust_byte_column(line, r.column);
    let start = Some(at)
        .filter(|&at| is_word_at(line, name, at))
        .or_else(|| line.match_indices(name).map(|(at, _)| at).find(|&at| is_word_at(line, name, at)))?;
    let head = line[..start].trim_end().strip_suffix('.')?.trim_end();
    let word = head.len() - head.trim_end_matches(is_js_word_char).len();
    let prefix = head[head.len() - word..].trim_start_matches(|c: char| c.is_ascii_digit());
    (!prefix.is_empty()).then(|| prefix.to_owned())
}
