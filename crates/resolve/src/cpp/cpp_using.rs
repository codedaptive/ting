//! `CppUsing`: one `using` declaration or directive, or namespace alias, a C or C++ file writes.

use super::cpp_using_kind::CppUsingKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CppUsing {
    pub(super) line: usize,
    pub(crate) kind: CppUsingKind,
    pub(crate) name: String,
    pub(crate) path: String,
}
