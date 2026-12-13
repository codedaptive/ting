//! `python_statement_starts`: which lines of a Python file start a statement.

/// Per line: whether it starts a statement, at bracket depth 0 and not continued by a trailing `\` (fork
/// `pythonStatementStarts`, `name-matcher.ts:567-589`). Brackets inside a quoted string do not count; a `\` in one
/// skips the next character. The caller passes comment-stripped lines.
pub(crate) fn python_statement_starts(lines: &[String]) -> Vec<bool> {
    let mut starts = Vec::with_capacity(lines.len());
    let mut depth: usize = 0;
    let mut continued = false;
    for line in lines {
        starts.push(depth == 0 && !continued);
        let mut quote = None;
        let mut chars = line.chars();
        while let Some(c) = chars.next() {
            match (quote, c) {
                (Some(_), '\\') => {
                    chars.next();
                }
                (Some(q), c) if c == q => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(c),
                (None, '(' | '[' | '{') => depth += 1,
                (None, ')' | ']' | '}') => depth = depth.saturating_sub(1),
                (None, _) => {}
            }
        }
        // The fork's `/\\\s*$/`.
        continued = line.trim_end().ends_with('\\');
    }
    starts
}
