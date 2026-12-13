//! JavaScript's `indexOf` on the lexer's chars (4fdda779 jsx-code.ts:263, 447, 472).

/// Where `needle` next starts at or after `from`.
pub fn find_from(src: &[char], needle: &str, from: usize) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    (from..=src.len().saturating_sub(needle.len())).find(|&k| src[k..].starts_with(&needle))
}
