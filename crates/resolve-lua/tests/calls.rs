//! Whether a Lua call is a library's. Expected values from fork name-matcher.ts:31766-31790.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_lua::{is_lua_library_call, match_lua_bare_call, LuaMemo};
use shared_model::{EdgeKind, Language, NodeKind};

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

const PATH: &str = "deps/json.lua";

#[test]
fn zut_match_lua_bare_call() {
    let print_fn = || node("own-print", NodeKind::Function, "print", "print", PATH, Language::Lua, 5);
    let mut byte = node("byte", NodeKind::Variable, "byte", "byte", PATH, Language::Lua, 1);
    byte.signature = Some("= string.byte".into());
    let rows = [
        ("a Lua global", Language::Lua, EdgeKind::Calls, "print", vec![], Some(None)),
        ("a Luau global", Language::Luau, EdgeKind::Calls, "typeof", vec![], Some(None)),
        ("a global the file defines", Language::Lua, EdgeKind::Calls, "print", vec![print_fn()], None),
        ("an alias of the library's", Language::Lua, EdgeKind::Calls, "byte", vec![byte], Some(None)),
        ("any other name", Language::Lua, EdgeKind::Calls, "encode", vec![], None),
        ("a dotted call", Language::Lua, EdgeKind::Calls, "string.print", vec![], None),
        ("not a call", Language::Lua, EdgeKind::References, "print", vec![], None),
        ("not Lua", Language::Python, EdgeKind::Calls, "print", vec![], None),
    ];
    for (case, language, kind, name, nodes, expected) in rows {
        let mut ctx = context_of(nodes);
        ctx.add_file(PATH, "local byte = string.byte\n\nreturn f(x)");
        let r = uref("caller", name, kind.into(), PATH, language, 3);
        let found = match_lua_bare_call(&r, &ctx, &LuaMemo::default()).map(|answer| answer.map(|m| m.target_node_id));
        assert_eq!(found, expected, "{case}");
    }
}
