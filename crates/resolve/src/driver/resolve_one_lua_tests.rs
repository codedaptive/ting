// codechi:test rit
//! Lua and Luau resolution through the driver.

use super::ReferenceResolver;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn n(id: &str, kind: NodeKind, name: &str, qualified: &str, path: &str, lang: Language, line: u32, end: u32) -> Node {
    let mut result = node(id, kind, name, qualified, path, lang, line);
    result.end_line = end;
    result
}

fn file(id: &str, path: &str, lang: Language) -> Node {
    n(id, NodeKind::File, path.rsplit('/').next().unwrap(), path, path, lang, 1, 1000)
}

fn source(lines: &[(usize, &str)]) -> String {
    let mut result = vec![""; lines.iter().map(|(line, _)| *line).max().unwrap()];
    for &(line, text) in lines {
        result[line - 1] = text;
    }
    result.join("\n")
}

fn answer(ctx: &MemoryContext, from: &str, path: &str, lang: Language, line: u32, name: &str, kind: EdgeKind) -> Option<(String, ResolvedBy, f64)> {
    let text = ctx.read_file(path).unwrap();
    let text = text.lines().nth(usize::try_from(line - 1).unwrap()).unwrap();
    let end = text.rfind(name).unwrap() + name.len();
    let mut r = uref(from, name, kind.into(), path, lang, line);
    r.column = u32::try_from(text[..end].encode_utf16().count()).unwrap();
    ReferenceResolver::new(ctx).resolve_one(&r).map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

mod integration {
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
        ctx.add_file(caller, &source(&[(8, "return function(ctx: Test.TestContext)"), (9, "\tctx:Describe(\"Some test\", function()") ]));
        ctx.add_file(target, &source(&[(254, "export type TestContext = {}"), (318, "function TestContext:Describe(name, callback)"), (337, "end")]));
        ctx.add_file("ci/Other.luau", "function Other:Describe() end");
        assert_eq!(answer(&ctx, "caller", caller, Language::Luau, 9, "ctx:Describe", EdgeKind::Calls), Some(("describe".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    #[test]
    fn zit_lua_self_colon_call() {
        let path = "modules/buffer-util/BufferReader.luau";
        let mut ctx = context_of(vec![
            n("caller", NodeKind::Method, "ReadInt8", "BufferReader::ReadInt8", path, Language::Luau, 51, 54),
            n("assert", NodeKind::Method, "_assertSize", "BufferReader::_assertSize", path, Language::Luau, 42, 46),
        ]);
        ctx.add_file(path, &source(&[(42, "function BufferReader:_assertSize(size)"), (46, "end"), (51, "function BufferReader:ReadInt8()"), (52, "  self:_assertSize(1)"), (54, "end")]));
        assert_eq!(answer(&ctx, "caller", path, Language::Luau, 52, "self:_assertSize", EdgeKind::Calls), Some(("assert".into(), ResolvedBy::InstanceMethod, 0.7)));
    }

    #[test]
    fn zit_lua_required_module_dotted_call() {
        let path = "deps/dns.lua";
        let mut ctx = context_of(vec![
            n("caller", NodeKind::Function, "loadResolverUnix", "loadResolverUnix", path, Language::Lua, 872, 875),
            n("read", NodeKind::Method, "readFileSync", "fs::readFileSync", "deps/fs.lua", Language::Lua, 1, 4),
        ]);
        ctx.add_file(path, &source(&[(40, "local fs = require('fs')"), (872, "local function loadResolverUnix()"), (873, "  fs.readFileSync('/etc/resolv.conf')"), (875, "end")]));
        ctx.add_file("deps/fs.lua", "function fs.readFileSync(path) end");
        assert_eq!(answer(&ctx, "caller", path, Language::Lua, 873, "fs.readFileSync", EdgeKind::Calls), Some(("read".into(), ResolvedBy::InstanceMethod, 0.7)));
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
        for (name, call) in [
            ("string.find", "  string.find(s, 'x')"),
            ("s:find", "  s:find('x')"),
        ] {
            ctx.add_file(path, &source(&[(1, "local function run(s)"), (2, call), (3, "end")]));
            let actual = answer(&ctx, "caller", path, Language::Lua, 2, name, EdgeKind::Calls);
            if actual.is_some() {
                failures.push((name, actual));
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_lua_require_member_alias() {
        let path = "deps/fs.lua";
        let target = "deps/utils.lua";
        let mut alias = n("alias", NodeKind::Variable, "adapt", "adapt", path, Language::Lua, 33, 33);
        alias.signature = Some("= require('utils').adapt".into());
        let mut ctx = context_of(vec![
            file("fs-file", path, Language::Lua), file("utils-file", target, Language::Lua), alias,
            n("caller", NodeKind::Method, "close", "fs::close", path, Language::Lua, 41, 43),
            n("adapt", NodeKind::Function, "adapt", "adapt", target, Language::Lua, 77, 80),
        ]);
        ctx.add_file(path, &source(&[(33, "local adapt = require('utils').adapt"), (41, "function fs.close(fd, callback)"), (42, "  return adapt(callback, uv.fs_close, fd)"), (43, "end")]));
        ctx.add_file(target, &source(&[(77, "local function adapt(c, fn, ...)"), (80, "end"), (115, "utils.adapt = adapt")]));
        assert_eq!(answer(&ctx, "caller", path, Language::Lua, 42, "adapt", EdgeKind::Calls), Some(("adapt".into(), ResolvedBy::Import, 0.9)));
    }

    #[test]
    fn zit_lua_library_member_alias() {
        let path = "deps/dns.lua";
        let mut alias = n("byte", NodeKind::Variable, "byte", "byte", path, Language::Lua, 51, 51);
        alias.signature = Some("= string.byte".into());
        let mut ctx = context_of(vec![alias, n("caller", NodeKind::Function, "run", "run", path, Language::Lua, 60, 62)]);
        ctx.add_file(path, &source(&[(51, "local byte = string.byte"), (60, "local function run(s)"), (61, "  return byte(s, 1)"), (62, "end")]));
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
            n("other", NodeKind::Function, "testRequire", "testRequire", other, Language::Lua, 20, 30), alias,
        ]);
        ctx.add_file(path, "local function run(x)\n  p(x)\nend");
        ctx.add_file(other, &source(&[(20, "local function testRequire()"), (24, "  local p = require('utils').prettyPrint"), (30, "end")]));
        assert_eq!(answer(&ctx, "caller", path, Language::Lua, 2, "p", EdgeKind::Calls), None);
    }

    macro_rules! import_case {
        ($test:ident, $lang:expr, $path:literal, $line:expr, $text:literal, $name:literal, $target:literal, $target_var:expr, $want:expr) => {
            #[test]
            fn $test() {
                let mut nodes = vec![
                    file("caller", $path, $lang), file("target", $target, $lang),
                    n("local-import", NodeKind::Import, $name, $name, $path, $lang, $line, $line),
                ];
                if $target_var {
                    nodes.push(n("target-var", NodeKind::Variable, $name, $name, $target, $lang, 1, 1));
                }
                let mut ctx = context_of(nodes);
                ctx.add_file($path, &source(&[($line, $text)]));
                ctx.add_file($target, "");
                assert_eq!(answer(&ctx, "caller", $path, $lang, $line, $name, EdgeKind::Imports), $want);
            }
        };
    }
    import_case!(zit_lua_roblox_require, Language::Luau, "ci/RunTests.luau", 4, "local Test = require(ServerScriptService.TestRunner.Test)", "Test", "ci/Test.luau", true, Some(("target".into(), ResolvedBy::Import, 0.9)));
    import_case!(zit_lua_require, Language::Lua, "deps/buffer.lua", 1, "local core = require('core')", "core", "deps/core.lua", false, Some(("target".into(), ResolvedBy::Import, 0.9)));
    import_case!(zit_lua_dotted_require, Language::Lua, "main.lua", 1, "local b = require('a.b')", "b", "lib/a/b/init.lua", false, Some(("target".into(), ResolvedBy::Import, 0.9)));
    import_case!(zit_lua_require_case_mismatch, Language::Luau, "modules/a/init.luau", 1, "local Signal = require(script.Parent.Parent.Parent.Signal)", "Signal", "modules/signal/init.luau", false, None);
}
