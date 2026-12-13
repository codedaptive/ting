//! `is_static_word`: the fork's `(?!static\b)` on a captured using name.

/// Whether a name captured as `[\w.]+` (or an alias, `[A-Za-z_]\w*`) after `using ` starts with the word `static`:
/// the fork's lookahead `(?!static\b)` (`name-matcher.ts:8065`, `8130`), which Rust's regex cannot write. Inside such a
/// capture the word ends at its end or at a `.`. With the lookahead failing, the fork's pattern matches nothing else
/// there, so dropping the capture is the same answer.
pub(crate) fn is_static_word(name: &str) -> bool {
    name.strip_prefix("static").is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}
