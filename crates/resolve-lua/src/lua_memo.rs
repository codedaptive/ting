//! `LuaMemo`: what the Lua alias and require steps read, kept for one resolver run. It has no behaviour of its own
//! beyond being empty or filled, so no test file: `require_file_node` (lua_memo_require_file_node.rs) fills `files`,
//! and `lua_module_member` fills `members`.

use std::cell::OnceCell;
use std::cell::RefCell;
use std::collections::HashMap;

use shared_model::Node;

/// The Lua steps' memos for one `ResolutionContext`: the project's `.lua` and `.luau` files, listed once from
/// `get_all_files` (the fork's `luaBasenameIndex`, import-resolver.ts), and each module member an alias names, keyed
/// `file\0a.b` (the fork's `LUA_MEMBERS`, name-matcher.ts:2613). The resolver replaces it with an empty one when
/// its caches are cleared.
#[derive(Default)]
pub struct LuaMemo {
    pub files: OnceCell<Vec<String>>,
    pub members: RefCell<HashMap<String, Option<Node>>>,
}
