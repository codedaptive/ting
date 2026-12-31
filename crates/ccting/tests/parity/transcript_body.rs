//! The answer part of a scenario transcript.

/// The lines before the first `--- stderr ---` or `--- exit <n> ---` line (one that starts with `--- ` and ends with
/// ` ---`): that tail is not part of the transcript's answer.
pub fn transcript_body(text: &str) -> impl Iterator<Item = &str> {
    text.lines().take_while(|l| !(l.starts_with("--- ") && l.ends_with(" ---")))
}
