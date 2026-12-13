//! `GoTypeText`: a Go type as written, with the file that gives its names their meaning.

use std::collections::HashMap;
use std::rc::Rc;

/// A Go type as written, with the file it is written in: that file's package and imports give its names their
/// meaning (fork `GoTypeText`, `src/resolution/name-matcher.ts:26811-26821`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GoTypeText {
    /// Whitespace collapsed: `[]*Item`, `map[string]model.Item`.
    pub text: String,
    pub file: String,
    /// The type parameters in scope where it is written, which are no package's types, with their constraints.
    pub params: Option<Rc<HashMap<String, String>>>,
}
