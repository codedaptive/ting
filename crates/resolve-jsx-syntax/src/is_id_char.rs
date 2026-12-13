//! `is_id_char`: the fork's `ID_CHAR` (4fdda779 callback-synthesizer.ts:2363).

/// `[\w$]`: an ASCII letter, digit, `_` or `$`; `None` (past either end) is none.
pub fn is_id_char(b: Option<u8>) -> bool {
    b.is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'$')
}
