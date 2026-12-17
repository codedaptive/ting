// codechi:test rit
//! A Lua `require` through `match_lua_require`. Expected values from fork import-resolver.ts:1945-1947, :3370-3377
//! and index.ts:2070-2077.

use super::match_lua_require::match_lua_require;
use crate::name_match::LuaMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn zut_match_lua_require() {
    for (case, language, kind, name, expected) in [
        ("a Lua module", Language::Lua, EdgeKind::Imports, "core", Some(Some("core-file"))),
        ("a Luau module", Language::Luau, EdgeKind::Imports, "core", Some(Some("core-file"))),
        ("an outside module", Language::Lua, EdgeKind::Imports, "cjson", Some(None)),
        ("not an import", Language::Lua, EdgeKind::Calls, "core", None),
        ("not Lua", Language::Python, EdgeKind::Imports, "core", None),
    ] {
        let mut ctx = context_of(vec![node("core-file", NodeKind::File, "core.lua", "deps/core.lua", "deps/core.lua", Language::Lua, 1)]);
        ctx.add_file("deps/buffer.lua", "local core = require('core')");
        ctx.add_file("deps/core.lua", "");
        let r = uref("caller", name, kind.into(), "deps/buffer.lua", language, 1);
        let found = match_lua_require(&r, &ctx, &LuaMemo::default())
            .map(|answer| answer.map(|m| (m.target_node_id, m.resolved_by, m.confidence)));
        assert_eq!(found, expected.map(|t| t.map(|id| (id.to_string(), ResolvedBy::Import, 0.9))), "{case}");
    }
}
