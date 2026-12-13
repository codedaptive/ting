//! `printed_files`: the files whose paths an answer's printed text shows.

/// The `files` whose path occurs in `text` at a path boundary, in the given order, repeats kept. A boundary is
/// before: the start of `text` or whitespace (a search hit's path opens its line; a callers or callees row and a
/// definition heading put a space before it); after: the end of `text`, whitespace or `:` (the `:<line>` or
/// call-site suffix, or nothing for line 0). So `src/a.rs` does not match inside `lib/src/a.rs`, and a path cut
/// short by the output cap does not match the whole path.
pub fn printed_files(text: &str, files: &[String]) -> Vec<String> {
    files.iter().filter(|file| printed(text, file)).cloned().collect()
}

/// Whether `path` occurs in `text` with a path boundary on both sides.
fn printed(text: &str, path: &str) -> bool {
    !path.is_empty()
        && text.match_indices(path).any(|(at, _)| {
            let before = text[..at].chars().next_back();
            let after = text[at + path.len()..].chars().next();
            before.is_none_or(char::is_whitespace) && after.is_none_or(|c| c.is_whitespace() || c == ':')
        })
}
