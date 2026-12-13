//! The `CallPosition` struct: where a call's name sits, as B1's places carry it (SPEC rule 59).
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// The span of a call's called name: the identifier, or the last path segment or method name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallPosition {
    /// 1-based line.
    pub line: u32,
    /// 0-based column, in UTF-16 code units, where the name starts.
    pub col: u32,
    /// 0-based column, in UTF-16 code units, where the name ends.
    pub end_col: u32,
}
