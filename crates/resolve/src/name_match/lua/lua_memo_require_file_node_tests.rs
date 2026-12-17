// codechi:test rit
//! The file node a Lua `require` loads. Expected values from fork import-resolver.ts:3319-3322, :3847-3886.

use super::LuaMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

#[test]
fn zut_lua_memo_require_file_node() {
    for (case, name, from, files, file_nodes, expected) in [
        ("a module beside it", "core", "deps/buffer.lua", &["deps/buffer.lua", "deps/core.lua"][..], &["deps/core.lua"][..], Some("deps/core.lua")),
        ("a dotted module's init", "a.b", "main.lua", &["main.lua", "lib/a/b/init.lua"], &["lib/a/b/init.lua"], Some("lib/a/b/init.lua")),
        ("a Luau leaf", "Test", "ci/RunTests.luau", &["ci/RunTests.luau", "ci/Test.luau"], &["ci/Test.luau"], Some("ci/Test.luau")),
        ("past a module with no file node to its init", "a", "main.lua", &["main.lua", "lib/a.lua", "lib/a/init.lua"], &["lib/a/init.lua"], Some("lib/a/init.lua")),
        ("no file node", "core", "deps/buffer.lua", &["deps/buffer.lua", "deps/core.lua"], &[], None),
        ("an outside module", "cjson", "deps/buffer.lua", &["deps/buffer.lua"], &[], None),
        ("an unreadable requiring file", "core", "deps/gone.lua", &["deps/core.lua"], &["deps/core.lua"], None),
    ] {
        let nodes = file_nodes.iter().map(|f| node(f, NodeKind::File, f, f, f, Language::Lua, 1)).collect();
        let mut ctx = context_of(nodes);
        for file in files {
            ctx.add_file(file, "");
        }
        let found = LuaMemo::default().require_file_node(name, from, &ctx).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{case}");
    }
}
