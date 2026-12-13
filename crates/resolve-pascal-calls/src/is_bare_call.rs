//! `is_bare_call`: whether a Pascal call named by a bare name is written bare.

use resolve_base_model::context::{file_lines, ResolutionContext};
use resolve_base_model::types::UnresolvedRef;
use shared_text::utf16_prefix;

use resolve_pascal_routines::line_text;

/// Whether the reference's name is one identifier and the text at its column (counted in UTF-16 units, as the fork
/// counts it) starts with that identifier, whatever its case (`Reset(F)`); the last call of a chain is named bare
/// too (`Reset` in `GetKey(P).Reset`) (the fork's `isBareCall`, pascal-scope.ts:143-152).
pub(crate) fn is_bare_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if identifier_len(&r.reference_name) != r.reference_name.len() || r.reference_name.is_empty() {
        return false;
    }
    let lines = file_lines(ctx, &r.file_path).unwrap_or_default();
    let line = line_text(&lines, r.line);
    let rest = &line[utf16_prefix(line, usize::try_from(r.column).unwrap_or(usize::MAX)).len()..];
    let written = &rest[..identifier_len(rest)];
    !written.is_empty() && written.eq_ignore_ascii_case(&r.reference_name)
}

/// The length of the ASCII identifier (`[A-Za-z_]\w*`) `text` starts with, 0 for none.
fn identifier_len(text: &str) -> usize {
    if !text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
        return 0;
    }
    text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(text.len())
}
