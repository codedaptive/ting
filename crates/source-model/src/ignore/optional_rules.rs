//! `optional_rules`: the matcher for a configured pattern list, or none.

use shared_files::GitignoreRules;

/// `None` for an empty list, the zero-config default that costs nothing; otherwise its rules. The fork's
/// `loadIncludeMatcher`, `loadExcludeMatcher` and `loadIncludeIgnoredMatcher`, with the patterns passed in.
pub fn optional_rules(patterns: &[String]) -> Option<GitignoreRules> {
    (!patterns.is_empty()).then(|| GitignoreRules::from_lines(patterns))
}
