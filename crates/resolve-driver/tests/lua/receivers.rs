use super::*;

#[test]
fn zit_lua_typed_luau_colon_call() {
    let caller = "modules/buffer-util/Buffer.test.luau";
    let target = "ci/Test.luau";
    let mut ctx = context_of(vec![
        n("caller", NodeKind::Function, "test", "test", caller, Language::Luau, 8, 12),
        n("type", NodeKind::TypeAlias, "TestContext", "TestContext", target, Language::Luau, 254, 262),
        n("describe", NodeKind::Method, "Describe", "TestContext::Describe", target, Language::Luau, 318, 337),
        n("decoy", NodeKind::Method, "Describe", "Other::Describe", "ci/Other.luau", Language::Luau, 1, 4),
    ]);
    ctx.add_file(
        caller,
        &source(&[(8, "return function(ctx: Test.TestContext)"), (9, "\tctx:Describe(\"Some test\", function()")]),
    );
    ctx.add_file(
        target,
        &source(&[
            (254, "export type TestContext = {}"),
            (318, "function TestContext:Describe(name, callback)"),
            (337, "end"),
        ]),
    );
    ctx.add_file("ci/Other.luau", "function Other:Describe() end");
    assert_eq!(
        answer(&ctx, "caller", caller, Language::Luau, 9, "ctx:Describe", EdgeKind::Calls),
        Some(("describe".into(), ResolvedBy::InstanceMethod, 0.9))
    );
}

#[test]
fn zit_lua_self_colon_call() {
    let path = "modules/buffer-util/BufferReader.luau";
    let mut ctx = context_of(vec![
        n("caller", NodeKind::Method, "ReadInt8", "BufferReader::ReadInt8", path, Language::Luau, 51, 54),
        n("assert", NodeKind::Method, "_assertSize", "BufferReader::_assertSize", path, Language::Luau, 42, 46),
    ]);
    ctx.add_file(
        path,
        &source(&[
            (42, "function BufferReader:_assertSize(size)"),
            (46, "end"),
            (51, "function BufferReader:ReadInt8()"),
            (52, "  self:_assertSize(1)"),
            (54, "end"),
        ]),
    );
    assert_eq!(
        answer(&ctx, "caller", path, Language::Luau, 52, "self:_assertSize", EdgeKind::Calls),
        Some(("assert".into(), ResolvedBy::InstanceMethod, 0.7))
    );
}

#[test]
fn zit_lua_required_module_dotted_call() {
    let path = "deps/dns.lua";
    let mut ctx = context_of(vec![
        n("caller", NodeKind::Function, "loadResolverUnix", "loadResolverUnix", path, Language::Lua, 872, 875),
        n("read", NodeKind::Method, "readFileSync", "fs::readFileSync", "deps/fs.lua", Language::Lua, 1, 4),
    ]);
    ctx.add_file(
        path,
        &source(&[
            (40, "local fs = require('fs')"),
            (872, "local function loadResolverUnix()"),
            (873, "  fs.readFileSync('/etc/resolv.conf')"),
            (875, "end"),
        ]),
    );
    ctx.add_file("deps/fs.lua", "function fs.readFileSync(path) end");
    assert_eq!(
        answer(&ctx, "caller", path, Language::Lua, 873, "fs.readFileSync", EdgeKind::Calls),
        Some(("read".into(), ResolvedBy::InstanceMethod, 0.7))
    );
}

#[test]
fn zit_lua_library_calls() {
    let path = "deps/dns.lua";
    let mut ctx = context_of(vec![
        n("caller", NodeKind::Function, "run", "run", path, Language::Lua, 1, 3),
        n("find", NodeKind::Method, "find", "Picker::find", "deps/picker.lua", Language::Lua, 1, 3),
    ]);
    ctx.add_file("deps/picker.lua", "function Picker:find() end");
    let mut failures = Vec::new();
    for (name, call) in [("string.find", "  string.find(s, 'x')"), ("s:find", "  s:find('x')")] {
        ctx.add_file(path, &source(&[(1, "local function run(s)"), (2, call), (3, "end")]));
        let actual = answer(&ctx, "caller", path, Language::Lua, 2, name, EdgeKind::Calls);
        if actual.is_some() {
            failures.push((name, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
