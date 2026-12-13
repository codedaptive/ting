//! `is_identifier`: the fork's `/^[A-Za-z_$][\w$]*$/` (4fdda779 frameworks/react.ts:664, 1892, 1928).

use crate::identifier_len::identifier_len;

/// Whether `s` is one identifier and nothing else (`^[A-Za-z_$][\w$]*$`).
pub fn is_identifier(s: &str) -> bool {
    !s.is_empty() && identifier_len(s) == s.len()
}
