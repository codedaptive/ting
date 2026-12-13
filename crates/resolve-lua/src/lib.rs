//! Lua for reference resolution.

mod is_lua_library_call;
mod is_lua_local;
mod lua_alias_expr;
mod lua_alias_target;
mod lua_global_functions;
mod lua_library_tables;
mod lua_local_decl;
mod lua_memo;
mod lua_memo_require_file_node;
mod lua_module_member;
mod match_lua_bare_call;
mod strip_lua_comments;

pub use is_lua_library_call::is_lua_library_call;
pub use is_lua_local::is_lua_local;
pub use lua_memo::LuaMemo;
pub use match_lua_bare_call::match_lua_bare_call;
