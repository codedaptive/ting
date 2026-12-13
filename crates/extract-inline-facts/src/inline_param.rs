//! The `InlineParam` struct: one parameter of an inlinable function.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// One parameter of a function, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineParam {
    /// The name it binds (`self`, and Python's `cls`, included); `None` for a Rust pattern.
    pub name: Option<String>,
    /// The parameter as written, with any type or default.
    pub text: String,
}
