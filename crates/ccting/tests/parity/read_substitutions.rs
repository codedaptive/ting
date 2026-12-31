//! Reads the literal substitutions a harness run hands the normaliser.
//!
//! The run writes one line per path it made, `<TOKEN><TAB><absolute path>` (bin/run-harness.sh), so the
//! normaliser can replace that run's own paths without guessing them.

/// The `(literal, token)` pairs in `text`, longest literal first, so a path is replaced before any path it starts
/// with (`/w/run/repo` before `/w/run`). Blank lines, `#` comments, lines without a tab and empty literals are
/// skipped.
pub fn read_substitutions(text: &str) -> Vec<(String, String)> {
    let mut subs: Vec<(String, String)> = text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .filter(|(_, literal)| !literal.is_empty())
        .map(|(token, literal)| (literal.to_string(), token.to_string()))
        .collect();
    subs.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
    subs
}
