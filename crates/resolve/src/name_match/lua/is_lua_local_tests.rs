// codechi:test rit
//! Whether a Lua declaration is a `local`. Expected values from fork name-matcher.ts:2205-2219.

use super::is_lua_local::is_lua_local;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

#[test]
fn zut_is_lua_local() {
    for (kind, text, line, expected) in [
        (NodeKind::Variable, "local x = 1", 1, true),
        (NodeKind::Function, "local function f() end", 1, true),
        (NodeKind::Constant, "  local a, x = 1, 2", 1, true),
        (NodeKind::Variable, "\tlocal", 1, true),
        (NodeKind::Variable, "x = 1", 1, false),
        (NodeKind::Variable, "localx = 1", 1, false),
        (NodeKind::Function, "function M.f() end", 1, false),
        (NodeKind::Method, "local function m() end", 1, false),
        (NodeKind::Variable, "local x = 1", 2, false),
    ] {
        let mut ctx = context_of(vec![node("x", kind, "x", "x", "a.lua", Language::Lua, line)]);
        ctx.add_file("a.lua", text);
        let candidate = node("x", kind, "x", "x", "a.lua", Language::Lua, line);
        assert_eq!(is_lua_local(&candidate, &ctx), expected, "{kind:?} {text:?} line {line}");
    }
}
