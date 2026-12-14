// Lua walker cases from the fork at 4fdda779 (languages/lua.ts:62-155). They run the whole walker, so they are
// integration tests.
use extract_base::lua::LuaExtractor;
use extract_base::tree_sitter::extract_tree_sitter;

#[path = "support/qualified.rs"]
mod qualified;
use qualified::node;

#[test]
fn lua_imports_and_functions_keep_their_owners_and_signatures() {
    let result = extract_tree_sitter(
        "init.lua",
        "local http = require('net.http')\nfunction configure(opts) end\nlocal function helper(x, y) end\n\
         function M.connect(host) end\nfunction M:send(data) end\n",
        &LuaExtractor,
    );
    let configure = node(&result, "configure");
    assert_eq!((configure.kind.as_str(), configure.language.as_str()), ("function", "lua"));
    assert_eq!(configure.signature.as_deref(), Some("(opts)"));
    assert_eq!(node(&result, "helper").signature.as_deref(), Some("(x, y)"));

    assert_eq!(node(&result, "M::connect").kind.as_str(), "method");
    assert_eq!(node(&result, "M::send").kind.as_str(), "method");
    assert_eq!(node(&result, "net.http").kind.as_str(), "import");
}
