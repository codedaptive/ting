//! The JSX lexer's state for one file (4fdda779 jsx-code.ts:131-155). Its methods are in the sibling `jsx_lexer_*`
//! files, one `impl` block each.

use std::collections::BTreeSet;

use resolve_jsx_tokens::Frame;
use resolve_jsx_tokens::Root;

pub(crate) struct JsxLexer {
    pub(crate) src: Vec<char>,
    pub(crate) n: usize,
    /// Ranges to blank, as start and end pairs, in source order.
    pub(crate) blanks: Vec<usize>,
    pub(crate) stack: Vec<Frame>,
    /// The elements opened among code that are still open, innermost last.
    pub(crate) roots: Vec<Root>,
    /// `<`s that failed to read as an element.
    pub(crate) operators: BTreeSet<usize>,
    pub(crate) i: usize,
    /// Whether the last token ends an expression: a `<` then compares, a `/` divides.
    pub(crate) expr_end: bool,
    /// Whether the last token is a `.`, so a keyword is a property's name.
    pub(crate) after_dot: bool,
    pub(crate) rereads: u32,
}
