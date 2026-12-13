//! Where a scan of a Python class body stands among its methods.

/// What a scan of a class body knows about the line it is on (the fork's scan state in
/// `pythonAttrStatementsUncached`, name-matcher.ts:28275-28281): the body's indent (its first statement line's),
/// the 1-based line and the signature of the method last opened at that indent, and the indent of the `def` nested
/// in that method whose lines are being passed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PythonMethodScope {
    pub body_indent: Option<usize>,
    pub def_start: Option<usize>,
    pub signature: Option<String>,
    pub nested_def_indent: Option<usize>,
}
