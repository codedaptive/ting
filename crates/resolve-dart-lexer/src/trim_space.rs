//! `trim_space`: a slice of the blanked code without its outer whitespace.

use crate::is_space::is_space;

/// `text` without leading and trailing whitespace, the fork's `trim()` (`dart-local-scope.ts:283`, `291`, `297`,
/// `305`); where the fork's `trimEnd()` (`:259`, `268`) is followed only by tests of the end, a full trim reads the
/// same.
pub fn trim_space(text: &[u8]) -> &[u8] {
    let start = text.iter().position(|&b| !is_space(b)).unwrap_or(text.len());
    let end = text.iter().rposition(|&b| !is_space(b)).map_or(start, |p| p + 1);
    &text[start..end]
}
