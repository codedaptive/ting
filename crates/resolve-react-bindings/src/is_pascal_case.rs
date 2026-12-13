//! `is_pascal_case`: the fork's `isPascalCase` (4fdda779 frameworks/react.ts:2371-2376).

/// `^[A-Z][a-zA-Z0-9]*$`.
pub fn is_pascal_case(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && s.bytes().all(|c| c.is_ascii_alphanumeric())
}
