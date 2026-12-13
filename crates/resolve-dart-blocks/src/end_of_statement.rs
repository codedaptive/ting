//! `end_of_statement`: where an expression or statement ends.

use crate::brackets::Brackets;

/// Where the expression or statement starting at `from` ends (fork `endOfStatement`, `dart-local-scope.ts:399-421`):
/// the first `;` (and, for an expression, `,`) outside the brackets it opens, or the close of the bracket around it:
/// the end of a `=> …` body in an argument list, a switch arm or a declaration. The end of the code when neither
/// comes, or a bracket it opens never closes.
pub fn end_of_statement(code: &[u8], b: &Brackets, from: usize, expression: bool) -> usize {
    let mut k = b.first_from(from);
    let mut pos = from;
    loop {
        let next = b.at.get(k).copied().unwrap_or(code.len());
        if let Some(end) = (pos..next).find(|&i| code[i] == b';' || (expression && code[i] == b',')) {
            return end;
        }
        if k >= b.at.len() || matches!(code[next], b')' | b']' | b'}') {
            return next;
        }
        let Some(close) = b.partner[k] else {
            return code.len();
        };
        pos = b.at[close] + 1;
        k = close + 1;
    }
}
