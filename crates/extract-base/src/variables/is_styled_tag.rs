//! The styled-components / emotion tag test (f2b04c92 tree-sitter.ts:2483).

/// `styled` followed by a word boundary: `styled.button`, `styled(Base)`, never `styledFoo`. The boundary is
/// ASCII-only, as JavaScript's `\b` without the `u` flag is, so a non-ASCII letter after `styled` still matches.
pub(crate) fn is_styled_tag(text: &str) -> bool {
    text.strip_prefix("styled")
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
}
