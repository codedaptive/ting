// codechi:test rit
//! Where a bare Lua call through a `local` alias goes. Expected values from fork name-matcher.ts:2514-2533.

use super::lua_alias_target::lua_alias_target;
use super::LuaMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

const PATH: &str = "deps/fs.lua";

fn alias(name: &str, signature: &str) -> Node {
    let mut n = node(name, NodeKind::Variable, name, name, PATH, Language::Lua, 1);
    n.end_line = 1;
    n.signature = Some(signature.into());
    n
}

#[test]
fn zut_lua_alias_target() {
    for (case, name, decl, text, expected) in [
        ("a module's function", "adapt", Some(alias("adapt", "= require('utils').adapt")), "local adapt = require('utils').adapt", Some(Some("adapt-fn"))),
        ("the standard library's", "fmt", Some(alias("fmt", "= string.format")), "local fmt = string.format", Some(None)),
        ("a local that is no alias", "n", Some(alias("n", "= 1 + 2")), "local n = 1 + 2", None),
        ("no local", "adapt", None, "", None),
    ] {
        let mut nodes = vec![
            node("fs-file", NodeKind::File, "fs.lua", PATH, PATH, Language::Lua, 1),
            node("utils-file", NodeKind::File, "utils.lua", "deps/utils.lua", "deps/utils.lua", Language::Lua, 1),
            node("adapt-fn", NodeKind::Function, "adapt", "adapt", "deps/utils.lua", Language::Lua, 3),
        ];
        nodes.extend(decl);
        let mut ctx = context_of(nodes);
        ctx.add_file(PATH, &format!("{text}\n\nreturn {name}(x)"));
        ctx.add_file("deps/utils.lua", "");
        let r = uref("fs-file", name, EdgeKind::Calls.into(), PATH, Language::Lua, 3);
        let found = lua_alias_target(&r, &ctx, &LuaMemo::default())
            .map(|answer| answer.map(|m| (m.target_node_id, m.resolved_by, m.confidence)));
        assert_eq!(found, expected.map(|t| t.map(|id| (id.to_string(), ResolvedBy::Import, 0.9))), "{case}");
    }
}
