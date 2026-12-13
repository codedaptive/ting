//! `RustModBlock`: an inline `mod name { … }`.

/// An inline module (the fork's `RustModBlock`), by the offsets of its braces.
#[derive(Debug, Clone, PartialEq)]
pub struct RustModBlock {
    pub name: String,
    pub open: usize,
    pub close: usize,
    /// The index, among the file's blocks, of the inline module it is declared in; `None` for the file's top level.
    pub parent: Option<usize>,
}
