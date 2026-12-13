//! `LUA_GLOBAL_FUNCTIONS`: Lua's global functions and the test runner's. Data only, so no test file.

/// Lua's global functions, Roblox's and busted's (fork `LUA_GLOBAL_FUNCTIONS`, name-matcher.ts:2500-2507): `local
/// type = type` is the standard library's `type`, and a bare `ipairs(t)` is Lua's unless its file defines its own.
pub(crate) const LUA_GLOBAL_FUNCTIONS: [&str; 44] = [
    "assert", "error", "ipairs", "pairs", "next", "type", "tostring", "tonumber", "setmetatable", "getmetatable",
    "rawget", "rawset", "rawequal", "rawlen", "select", "pcall", "xpcall", "unpack", "print", "load", "loadstring",
    "loadfile", "dofile", "collectgarbage", "require", "setfenv", "getfenv", "newproxy", "typeof", "warn", "tick", "wait",
    "describe", "it", "before_each", "after_each", "setup", "teardown", "lazy_setup", "lazy_teardown", "pending", "finally",
    "insulate", "expose",
];
