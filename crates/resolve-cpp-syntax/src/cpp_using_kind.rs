//! `CppUsingKind`: which of the three `using` forms a C++ file writes.

/// A `using` declaration (`using leveldb::FilterPolicy;`), a `using` directive (`using namespace leveldb;`) or a
/// namespace alias (`namespace _pbi = ::google::protobuf::internal;`) (fork `CppUsing.kind`, cpp-supertypes.ts:459).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CppUsingKind {
    Declaration,
    Directive,
    Alias,
}
