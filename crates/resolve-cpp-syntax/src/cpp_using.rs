//! `CppUsing`: one `using` declaration or directive, or namespace alias, a C or C++ file writes.

use crate::cpp_using_kind::CppUsingKind;

/// One `using` a file writes (fork `CppUsing`, cpp-supertypes.ts:456-464).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CppUsing {
    /// The 1-based line it starts on.
    pub line: usize,
    pub kind: CppUsingKind,
    /// The name it brings in: the declared name (`FilterPolicy`), the alias (`_pbi`), empty for a directive.
    pub name: String,
    /// What it names, white space dropped: `leveldb::FilterPolicy`, `leveldb`, `::google::protobuf::internal`.
    pub path: String,
}
