//! `enclosing_block`: the statement block right around an offset.

use crate::brackets::Brackets;
use crate::is_type_body::is_type_body;

/// The index of the `{` right around offset `at` when it holds statements, not a class or extension body (fork
/// `enclosingBlock`, `dart-local-scope.ts:388-392`).
pub fn enclosing_block(code: &[u8], b: &Brackets, at: usize) -> Option<usize> {
    b.innermost(code, at).filter(|&k| code[b.at[k]] == b'{' && !is_type_body(code, b.at[k]))
}
