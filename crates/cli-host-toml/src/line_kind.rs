//! `LineKind`: what one line of TOML text is to detect and remove.

/// A line's kind, as `line_kinds` reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineKind {
    /// Inside a multi-line value a key line above left open: part of that value, never a header or a key line.
    Value,
    /// Outside a value and starts with `[` after trimming: a table header, or a line that ends the table above.
    Header,
    /// Any other line outside a value: a key line, a comment or a blank line.
    Plain,
}
