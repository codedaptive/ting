//! Which lines of a Python file start a statement.

use resolve_base_model::context::ResolutionContext;

use super::{python_code_bytes, python_member_lines};

/// Per line of `file_path` (as `python_member_lines` reads it): does it start a statement (fork
/// `pythonStatementStarts`, name-matcher.ts:567-589)? A line starts one when the lines before it leave every
/// bracket closed and the line before does not end in a `\` continuation. Brackets inside a quoted string on the
/// line do not count; a closing bracket never takes the depth below zero.
pub fn python_statement_starts(file_path: &str, ctx: &dyn ResolutionContext) -> Vec<bool> {
    let mut depth = 0usize;
    let mut continued = false;
    python_member_lines(file_path, ctx)
        .iter()
        .map(|line| {
            let starts = depth == 0 && !continued;
            for (_, c) in python_code_bytes(line) {
                match c {
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
            continued = line.trim_end().ends_with('\\');
            starts
        })
        .collect()
}
