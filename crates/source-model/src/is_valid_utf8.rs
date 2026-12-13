//! `is_valid_utf8`: strict UTF-8 validity.

/// Whether `bytes` decode as strict UTF-8, as the fork's fatal `TextDecoder` checks them (a BOM is valid).
pub fn is_valid_utf8(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok()
}
