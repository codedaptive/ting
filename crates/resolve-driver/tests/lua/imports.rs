use super::*;

fn import(
    lang: Language,
    path: &str,
    line: u32,
    text: &str,
    name: &str,
    target: &str,
    target_var: bool,
) -> Option<(String, ResolvedBy, f64)> {
    let mut nodes = vec![
        file("caller", path, lang),
        file("target", target, lang),
        n("local-import", NodeKind::Import, name, name, path, lang, line, line),
    ];
    if target_var {
        nodes.push(n("target-var", NodeKind::Variable, name, name, target, lang, 1, 1));
    }
    let mut ctx = context_of(nodes);
    ctx.add_file(path, &source(&[(line as usize, text)]));
    ctx.add_file(target, "");
    answer(&ctx, "caller", path, lang, line, name, EdgeKind::Imports)
}

#[test]
fn zit_lua_roblox_require() {
    let found = import(
        Language::Luau,
        "ci/RunTests.luau",
        4,
        "local Test = require(ServerScriptService.TestRunner.Test)",
        "Test",
        "ci/Test.luau",
        true,
    );
    assert_eq!(found, Some(("target".into(), ResolvedBy::Import, 0.9)));
}

#[test]
fn zit_lua_require() {
    let found =
        import(Language::Lua, "deps/buffer.lua", 1, "local core = require('core')", "core", "deps/core.lua", false);
    assert_eq!(found, Some(("target".into(), ResolvedBy::Import, 0.9)));
}

#[test]
fn zit_lua_dotted_require() {
    let found = import(Language::Lua, "main.lua", 1, "local b = require('a.b')", "b", "lib/a/b/init.lua", false);
    assert_eq!(found, Some(("target".into(), ResolvedBy::Import, 0.9)));
}

#[test]
fn zit_lua_require_case_mismatch() {
    let found = import(
        Language::Luau,
        "modules/a/init.luau",
        1,
        "local Signal = require(script.Parent.Parent.Parent.Signal)",
        "Signal",
        "modules/signal/init.luau",
        false,
    );
    assert_eq!(found, None);
}
