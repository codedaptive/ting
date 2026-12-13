//! The Lua walker configuration, fork 4fdda779 languages/lua.ts:62-155 (`luaExtractor`). Stateless; each file gets its
//! own walker context.

/// Lua's tree-sitter walker: its grammar mappings, hooks and metadata are in lua_language.rs, lua_hooks.rs and
/// lua_metadata.rs.
#[derive(Default)]
pub struct LuaExtractor;
