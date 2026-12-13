//! `utf16_len`: a text's length in the unit the index stores columns in.
//!
//! Pure, and tested through its callers: `name_span_tests.rs` (`zut_name_span_unicode`) and `code_name_spans_tests.rs`
//! (`zut_code_name_spans_utf16_columns`).

/// The length of `text` in UTF-16 code units (rule 37's position unit), saturating at `u32::MAX`.
pub(super) fn utf16_len(text: &str) -> u32 {
    u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
}
