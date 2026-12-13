//! `is_distinctive_identifier`: the fork's `isDistinctiveIdentifier` (query-utils.ts).

/// Whether a query token, as typed, looks like a deliberate code identifier rather than a dictionary word: it has a
/// `_` or an ASCII digit, or an ASCII capital after its first character (camelCase, PascalCase, an acronym). A word
/// capitalized only at the start (`Screen`) is a plain word: sentence starts and proper nouns are no signal.
pub fn is_distinctive_identifier(token: &str) -> bool {
    if token.contains(|c: char| c == '_' || c.is_ascii_digit()) {
        return true;
    }
    token.chars().skip(1).any(|c| c.is_ascii_uppercase())
}
