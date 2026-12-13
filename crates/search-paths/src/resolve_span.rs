//! `resolve_span`: the fork's `resolveSpan` (query-paths.ts).

use super::lower_path_index::LowerPathIndex;

/// Longest span-to-suffix walk per span: 8 covers an absolute macOS path over a deeply nested repo-relative file.
const MAX_SUFFIX_TRIES: usize = 8;

/// The indexed paths a normalized, lowercased span names, and whether it named too many.
///
/// An exact match wins. Otherwise segment-aligned suffixes are tried, dropping leading segments one at a time (at
/// most 8 tries), so an absolute path or one prefixed with the repo directory still lands on the repo-relative
/// file. Suffixes only get shorter and so only match more: the walk stops at the first that matches anything,
/// resolved when it matches at most `max_matches`, ambiguous (no matches, true) as soon as it matches more.
pub(super) fn resolve_span(
    normalized_lower: &str,
    index: &LowerPathIndex,
    max_matches: usize,
) -> (Vec<String>, bool) {
    if let Some(&i) = index.by_lower.get(normalized_lower) {
        return (vec![index.entries[i].1.clone()], false);
    }
    let segments: Vec<&str> = normalized_lower
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();
    for drop in 0..segments.len().min(MAX_SUFFIX_TRIES) {
        let suffix = segments[drop..].join("/");
        let with_slash = format!("/{suffix}");
        let mut matches = Vec::new();
        for (lower, original) in &index.entries {
            if *lower == suffix || lower.ends_with(&with_slash) {
                matches.push(original.clone());
                if matches.len() > max_matches {
                    return (Vec::new(), true);
                }
            }
        }
        if !matches.is_empty() {
            return (matches, false);
        }
    }
    (Vec::new(), false)
}
