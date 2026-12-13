//! `Statement`: one statement-shaped element of a mapper body.

use std::ops::Range;

/// One `<verb …>…</verb>` element the fork's statement regex matches. Every offset is in UTF-16 units of the whole
/// text (the fork's `bodyStart + m.index`), not of the root's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Statement {
    /// The element name: `select`, `insert`, `update`, `delete`, `sql`, and for iBatis `statement` or `procedure`.
    pub verb: String,
    /// The whole element, from its `<` to past the `>` of its closing tag.
    pub span: Range<usize>,
    /// The opening tag's attribute text, between the verb and the `>`.
    pub attrs: Range<usize>,
    /// The text between the opening tag and the closing tag.
    pub body: Range<usize>,
}
