//! `holder_extent`: a holder's own text, from its first column to its last (fork name-matcher.ts:15499).

use std::sync::Arc;

use resolve_base_model::context::ResolutionContext;
use resolve_base_text::rust_byte_column;
use ::shared_model::Node;
use ::strip_comments_strings::blank_string_contents;
use ::strip_comments_languages::{strip_comments_for_regex, CommentLang};

/// A holder's own text (fork `holderExtent`, name-matcher.ts:15499-15508), as `(lines, extent, code)`: the file's
/// lines (`read_lines`), the holder's text from its start column on its first line to its end column on its last
/// with comments blanked as TypeScript's, and that text with string contents blanked too. Columns are read as UTF-16
/// units, as the fork's string slices do. `None` when the file cannot be read or the holder's lines lie past its end.
pub fn holder_extent(
    container: &Node,
    ctx: &dyn ResolutionContext,
) -> Option<(Arc<[String]>, String, String)> {
    let lines = ctx.read_lines(&container.file_path)?;
    let first = usize::try_from(container.start_line.saturating_sub(1)).ok()?;
    let end = usize::try_from(container.end_line).ok()?.min(lines.len());
    let mut extent_lines: Vec<&str> = lines.get(first..end)?.iter().map(String::as_str).collect();
    let last = extent_lines.len().checked_sub(1)?;
    let last_line = extent_lines[last];
    extent_lines[last] = &last_line[..rust_byte_column(last_line, container.end_column)];
    let first_line = extent_lines[0];
    extent_lines[0] = &first_line[rust_byte_column(first_line, container.start_column)..];
    let extent = strip_comments_for_regex(&extent_lines.join("\n"), CommentLang::TypeScript);
    let code = blank_string_contents(&extent, None);
    Some((lines, extent, code))
}
