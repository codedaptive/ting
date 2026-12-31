// codechi:test rit
//! Whether a Lua call is a library's. Expected values from fork name-matcher.ts:31766-31790.

use super::is_lua_library_call::is_lua_library_call;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn zut_is_lua_library_call() {
    for (receiver, method, name, qualified, expected) in [
        ("string", "find", "string.find", "Picker::find", true),
        ("string", "find", "string.find", "string::find", false),
        ("ngx", "sleep", "ngx.sleep", "ngx.sleep", false),
        ("vim.api", "split", "vim.api.split", "Build::split", true),
        ("assert:x", "truthy", "assert:x:truthy", "Cond::truthy", true),
        ("stringx", "find", "stringx.find", "Picker::find", false),
        ("s", "find", "s:find", "Picker::find", true),
        ("s", "find", "s.find", "Picker::find", false),
        ("s", "open", "s:open", "File::open", false),
        ("fs", "open", "fs.open", "fs::open", false),
    ] {
        let r = uref("c", name, EdgeKind::Calls.into(), "a.lua", Language::Lua, 1);
        let candidate = node("m", NodeKind::Method, method, qualified, "b.lua", Language::Lua, 1);
        assert_eq!(is_lua_library_call(receiver, method, &r, &candidate), expected, "{name} {qualified}");
    }
}
