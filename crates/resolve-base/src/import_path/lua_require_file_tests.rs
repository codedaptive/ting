// codechi:test zut
//! `lua_require_file`: dotted and leaf requires to module files, by suffix at a `/` boundary, nearest package first,
//! passing over a best match with no file node.

use super::lua_require_file::lua_require_file;

#[test]
fn zut_lua_require_file_rows() {
    // import-resolver.ts:3847-3886; every file has a file node unless the row lists it as lacking one.
    let rows: &[(&str, &str, &[&str], &[&str], Option<&str>)] = &[
        ("", "deps/buffer.lua", &["deps/.lua"], &[], None),
        ("core", "deps/buffer.lua", &["deps/buffer.lua", "deps/core.lua"], &[], Some("deps/core.lua")),
        ("a.b", "main.lua", &["lib/a/b.lua.bak", "lib/a/b/init.lua"], &[], Some("lib/a/b/init.lua")),
        ("Test", "ci/RunTests.luau", &["ci/RunTests.luau", "ci/Test.luau"], &[], Some("ci/Test.luau")),
        ("Signal", "init.luau", &["modules/signal/init.luau"], &[], None),
        (
            "utils",
            "deps/fs.lua",
            &["other/pkg/utils.lua", "deps/utils.lua"],
            &[],
            Some("deps/utils.lua"),
        ),
        ("utils", "x.lua", &["b/utils.lua", "a/utils.lua"], &[], Some("b/utils.lua")),
        ("x", "lib/x.lua", &["lib/x.lua", "lib/x/init.lua"], &[], Some("lib/x/init.lua")),
        ("utils", "lib/main.lua", &["lib/myutils.lua"], &[], None),
        ("utils", "main.lua", &["utils.lua"], &[], Some("utils.lua")),
        ("a", "main.lua", &["lib/a.lua", "lib/a/init.lua"], &["lib/a.lua"], Some("lib/a/init.lua")),
        ("core", "main.lua", &["deps/core.lua"], &["deps/core.lua"], None),
    ];
    for (name, from, files, without_node, want) in rows {
        let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
        let file_node = |file: &str| (!without_node.contains(&file)).then(|| file.to_string());
        assert_eq!(
            lua_require_file(name, from, &files, file_node).as_deref(),
            *want,
            "require {name:?} from {from}"
        );
    }
}
