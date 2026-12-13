//! `skip_space`: the first non-blank offset.

use crate::is_space::is_space;

/// The first offset at or after `at` that is not whitespace, or the end of `code` (fork `skipSpace`,
/// `dart-local-scope.ts:433-436`).
pub fn skip_space(code: &[u8], at: usize) -> usize {
    at + code.get(at..).map_or(0, |rest| rest.iter().take_while(|&&b| is_space(b)).count())
}
