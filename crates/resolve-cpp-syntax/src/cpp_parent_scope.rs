//! `cpp_parent_scope`: the scope a C++ declaration is declared in.

/// The text before the last `::` of `qualified`, `""` when there is none (fork `parentScope`,
/// cpp-type-aliases.ts:187-190): `leveldb::MemTable` for `leveldb::MemTable::Table`.
pub fn cpp_parent_scope(qualified: &str) -> &str {
    qualified.rsplit_once("::").map_or("", |(scope, _)| scope)
}
