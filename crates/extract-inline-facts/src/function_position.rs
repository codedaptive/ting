//! The `FunctionPosition` struct: where a function starts, as the index's node rows carry it.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// The start of a Rust `function_item` or a Python `function_definition` (after any decorators), as
/// `shared_model::Node` carries it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionPosition {
    /// 1-based line.
    pub start_line: u32,
    /// 0-based column in UTF-16 code units.
    pub start_column: u32,
}
