use super::*;

#[test]
fn zit_lua_require_member_alias() {
    let path = "deps/fs.lua";
    let target = "deps/utils.lua";
    let mut alias = n("alias", NodeKind::Variable, "adapt", "adapt", path, Language::Lua, 33, 33);
    alias.signature = Some("= require('utils').adapt".into());
    let mut ctx = context_of(vec![
        file("fs-file", path, Language::Lua),
        file("utils-file", target, Language::Lua),
        alias,
        n("caller", NodeKind::Method, "close", "fs::close", path, Language::Lua, 41, 43),
        n("adapt", NodeKind::Function, "adapt", "adapt", target, Language::Lua, 77, 80),
    ]);
    ctx.add_file(
        path,
        &source(&[
            (33, "local adapt = require('utils').adapt"),
            (41, "function fs.close(fd, callback)"),
            (42, "  return adapt(callback, uv.fs_close, fd)"),
            (43, "end"),
        ]),
    );
    ctx.add_file(
        target,
        &source(&[(77, "local function adapt(c, fn, ...)"), (80, "end"), (115, "utils.adapt = adapt")]),
    );
    assert_eq!(
        answer(&ctx, "caller", path, Language::Lua, 42, "adapt", EdgeKind::Calls),
        Some(("adapt".into(), ResolvedBy::Import, 0.9))
    );
}

#[test]
fn zit_lua_library_member_alias() {
    let path = "deps/dns.lua";
    let mut alias = n("byte", NodeKind::Variable, "byte", "byte", path, Language::Lua, 51, 51);
    alias.signature = Some("= string.byte".into());
    let mut ctx = context_of(vec![alias, n("caller", NodeKind::Function, "run", "run", path, Language::Lua, 60, 62)]);
    ctx.add_file(
        path,
        &source(&[
            (51, "local byte = string.byte"),
            (60, "local function run(s)"),
            (61, "  return byte(s, 1)"),
            (62, "end"),
        ]),
    );
    assert_eq!(answer(&ctx, "caller", path, Language::Lua, 61, "byte", EdgeKind::Calls), None);
}

#[test]
fn zit_lua_global_calls() {
    let path = "deps/json.lua";
    let mut failures = Vec::new();
    for (name, call) in [("type", "  type(x)"), ("print", "  print(x)")] {
        let mut ctx = context_of(vec![
            n("caller", NodeKind::Function, "run", "run", path, Language::Lua, 1, 3),
            n("other-global", NodeKind::Function, name, name, "deps/los.lua", Language::Lua, 90, 92),
        ]);
        ctx.add_file(path, &source(&[(1, "local function run(x)"), (2, call), (3, "end")]));
        ctx.add_file("deps/los.lua", &source(&[(90, &format!("function {name}()")), (92, "end")]));
        let actual = answer(&ctx, "caller", path, Language::Lua, 2, name, EdgeKind::Calls);
        if actual.is_some() {
            failures.push((name, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn zit_lua_other_files_local_is_not_visible() {
    let path = "tests/test-path.lua";
    let other = "tests/test-require.lua";
    let mut alias = n("p", NodeKind::Variable, "p", "p", other, Language::Lua, 24, 24);
    alias.signature = Some("= require('utils').prettyPrint".into());
    let mut ctx = context_of(vec![
        n("caller", NodeKind::Function, "run", "run", path, Language::Lua, 1, 3),
        n("other", NodeKind::Function, "testRequire", "testRequire", other, Language::Lua, 20, 30),
        alias,
    ]);
    ctx.add_file(path, "local function run(x)\n  p(x)\nend");
    ctx.add_file(
        other,
        &source(&[(20, "local function testRequire()"), (24, "  local p = require('utils').prettyPrint"), (30, "end")]),
    );
    assert_eq!(answer(&ctx, "caller", path, Language::Lua, 2, "p", EdgeKind::Calls), None);
}
