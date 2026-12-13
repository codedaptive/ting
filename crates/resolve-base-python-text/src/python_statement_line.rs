//! One statement-level line of a Python scope, as `python_statement_lines` reads it.

/// One statement-level line of a scope: its 1-based line number; `text`, the line with its strings blanked
/// (`python_blank_string_contents`), trimmed; `joined`, that text without a trailing `\` and with each line that
/// continues it (an open bracket or a trailing `\`) appended after a space, trimmed and without its own trailing `\`;
/// and, when the line is the header of a nested `def` or `class`, its name (nothing is then appended to `joined`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonStatementLine {
    pub line: usize,
    pub text: String,
    pub joined: String,
    pub nested: Option<String>,
}
