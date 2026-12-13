//! `split_wildcard`: an alias pattern split at its `*`.

use super::alias_pattern::AliasPattern;

/// The pattern text as an `AliasPattern` with no replacements yet: prefix and suffix around the first `*`; a pattern
/// without one is all prefix.
pub(super) fn split_wildcard(pattern: &str, replacements: Vec<String>) -> AliasPattern {
    match pattern.split_once('*') {
        Some((prefix, suffix)) => AliasPattern {
            prefix: prefix.into(),
            suffix: suffix.into(),
            has_wildcard: true,
            replacements,
        },
        None => AliasPattern {
            prefix: pattern.into(),
            suffix: String::new(),
            has_wildcard: false,
            replacements,
        },
    }
}
