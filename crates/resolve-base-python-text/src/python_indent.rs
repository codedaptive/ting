//! The indent of a Python line.

/// The number of characters of `line`'s leading whitespace (the fork's `l.length - l.trimStart().length`,
/// name-matcher.ts:828, :28140 and :28274: JavaScript counts UTF-16 units, one per character below U+10000,
/// where every whitespace character lies).
pub fn python_indent(line: &str) -> usize {
    line.chars().count() - line.trim_start().chars().count()
}
