//! `normalize_name_token`: the fork's `normalizeNameToken` (query-utils.ts).

/// `raw` lowercased with everything but ASCII letters and digits removed: the form project-name tokens and query
/// words are compared in.
pub fn normalize_name_token(raw: &str) -> String {
    raw.to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        .collect()
}
