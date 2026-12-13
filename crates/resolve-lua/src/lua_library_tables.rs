//! `LUA_LIBRARY_TABLES`: the tables of Lua's standard and host libraries.

/// Lua's standard and host libraries (fork `LUA_LIBRARY_TABLES`, name-matcher.ts:31766-31775): a call through one of
/// these tables is the library's, never the one project method that shares its name (busted's `assert.truthy`,
/// `string.find`, Neovim's `vim.split`).
pub(crate) const LUA_LIBRARY_TABLES: [&str; 20] = [
    "string", "table", "math", "io", "os", "coroutine", "debug", "utf8", "package", "bit", "bit32", "jit", "ffi",
    "vim", "ngx", "assert", "spy", "stub", "mock", "love",
];
