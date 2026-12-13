//! `source_ref`: an unresolved Rust reference written at a fixture's text, for the Rust rule tests.

use super::uref;
use crate::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;

/// A reference named `name`, from node `from`, written at the first occurrence of `text` in `source` (`file`): its line
/// and its column (bytes from the line start) are where the text starts.
pub fn source_ref(
    source: &str,
    text: &str,
    name: &str,
    from: &str,
    file: &str,
    kind: ReferenceKind,
) -> UnresolvedRef {
    let at = source
        .find(text)
        .unwrap_or_else(|| panic!("`{text}` is written in the fixture"));
    let line_start = source[..at].rfind('\n').map_or(0, |i| i + 1);
    let line = u32::try_from(source[..at].matches('\n').count()).unwrap_or(0) + 1;
    let mut r = uref(from, name, kind, file, Language::Rust, line);
    r.column = u32::try_from(at - line_start).unwrap_or(0);
    r
}
