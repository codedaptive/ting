//! The bracket depth after one character of Python text.

/// The bracket depth after `c`: one deeper after `(`, `[` or `{`, one shallower (never below 0) after `)`, `]` or
/// `}`, else unchanged (the fork's count in `pythonAssignTargets` and `pythonDefStatements`, name-matcher.ts:28103-28104
/// and :28150-28151).
pub fn python_bracket_depth(c: char, depth: usize) -> usize {
    match c {
        '(' | '[' | '{' => depth + 1,
        ')' | ']' | '}' => depth.saturating_sub(1),
        _ => depth,
    }
}
