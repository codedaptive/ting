//! `CppUsingKind`: which of the three `using` forms a C++ file writes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CppUsingKind {
    Declaration,
    Directive,
    Alias,
}
