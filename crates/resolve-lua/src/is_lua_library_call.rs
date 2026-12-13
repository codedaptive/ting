//! `is_lua_library_call`: whether a Lua call is a library's rather than a project method's.

use crate::lua_library_tables::LUA_LIBRARY_TABLES;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Lua's string methods, reached with `s:find(…)` on any string (fork `LUA_STRING_METHODS`,
/// name-matcher.ts:31776-31779).
const LUA_STRING_METHODS: [&str; 12] = [
    "find", "match", "gmatch", "gsub", "sub", "format", "upper", "lower", "len", "rep", "byte", "reverse",
];

/// Whether a Lua call is a library's rather than `candidate`'s (fork `isLuaLibraryCall`, name-matcher.ts:31781-31790):
/// its receiver's root (up to the first `.` or `:`) is a library table (`LUA_LIBRARY_TABLES`) the candidate is not
/// declared under (its qualified name's first segment, up to the first `::` or `.`: kong's globalpatches do define
/// `ngx.sleep`); or, through any other receiver, the method is a string method written `:method` (`s:find`).
pub fn is_lua_library_call(receiver: &str, method: &str, r: &UnresolvedRef, candidate: &Node) -> bool {
    let root = receiver.split(['.', ':']).next().unwrap_or(receiver);
    if LUA_LIBRARY_TABLES.contains(&root) {
        let qn = &candidate.qualified_name;
        let end = [qn.find("::"), qn.find('.')].into_iter().flatten().min().unwrap_or(qn.len());
        return &qn[..end] != root;
    }
    LUA_STRING_METHODS.contains(&method)
        && r.reference_name
            .strip_suffix(method)
            .is_some_and(|head| head.ends_with(':'))
}
