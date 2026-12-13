//! `is_ts_token_char`: whether a character can be part of a TS/JS name token.

/// A character of a TS/JS token, JavaScript's ASCII `[\w$#]` (fork `TS_TOKEN_CHAR`, `name-matcher.ts:30127`).
pub(crate) fn is_ts_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '#')
}
