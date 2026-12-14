//! Lua's walker mappings, hooks and metadata, from languages/lua.ts at 4fdda779. Luau's walker shares the
//! receiver and `require` hooks.

mod lua_extractor;
mod lua_hooks;
mod lua_language;
mod lua_metadata;
mod lua_require_module;

pub use lua_extractor::LuaExtractor;
pub(crate) const FUNCTIONS: &[&str] = &["function_declaration"];
pub(crate) const CALLS: &[&str] = &["function_call"];
pub(crate) const VARIABLES: &[&str] = &["variable_declaration", "assignment_statement"];
