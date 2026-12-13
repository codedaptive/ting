//! `pattern_refusal`: the sentence `grep` answers for a pattern the search refuses.

/// The success-shaped refusal of `pattern`, with the search's own `message` for why it was refused, and how to go on.
pub(crate) fn pattern_refusal(pattern: &str, message: &str) -> String {
    format!("invalid pattern \"{pattern}\": {message}. Fix the regex, or pass fixed: true to search for it literally.")
}
