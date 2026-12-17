// codechi:test rit
//! The member of a required Lua module an alias names. Expected values from fork name-matcher.ts:2613-2683.

use super::lua_module_member::lua_module_member;
use super::LuaMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, Node, NodeKind};

const FROM: &str = "kong/init.lua";
const MODULE: &str = "kong/m.lua";

fn at(id: &str, kind: NodeKind, name: &str, qualified: &str, path: &str, line: u32, signature: Option<&str>) -> Node {
    let mut n = node(id, kind, name, qualified, path, Language::Lua, line);
    n.signature = signature.map(String::from);
    n
}

fn file(path: &str) -> Node {
    at(path, NodeKind::File, path, path, path, 1, None)
}

/// `path` of `require('m')` from `kong/init.lua`, with `kong/m.lua` holding `nodes` and the text `text`, and
/// `kong/s.lua` (`require('s')`) holding the function `splitn` and requiring `m` back.
fn member(path: &[&str], nodes: Vec<Node>, text: &str) -> Option<Option<String>> {
    let mut all = vec![file(FROM), file(MODULE), file("kong/s.lua"), at("s-splitn", NodeKind::Function, "splitn", "splitn", "kong/s.lua", 2, None)];
    all.push(at("s-m", NodeKind::Variable, "m", "m", "kong/s.lua", 1, Some("= require('m')")));
    all.extend(nodes);
    let mut ctx = context_of(all);
    ctx.add_file(FROM, "");
    ctx.add_file(MODULE, text);
    ctx.add_file("kong/s.lua", "local m = require('m')\nlocal function splitn() end\nreturn { back = m.back }");
    let path: Vec<String> = path.iter().map(|s| s.to_string()).collect();
    lua_module_member("m", &path, FROM, &ctx, &LuaMemo::default(), 0).map(|found| found.map(|n| n.id))
}

#[test]
fn zut_lua_module_member() {
    let check = |id: &str, qualified: &str, kind: NodeKind| at(id, kind, "check", qualified, MODULE, 2, None);
    let phase = at("phase", NodeKind::Function, "check_phase", "check_phase", MODULE, 1, None);
    let s_alias = at("alias", NodeKind::Variable, "splitn", "splitn", MODULE, 1, Some("= require('s').splitn"));
    let s_local = at("s-local", NodeKind::Variable, "s", "s", MODULE, 1, Some("= require('s')"));
    let global = at("version", NodeKind::Variable, "VERSION", "VERSION", MODULE, 1, None);
    let cases: Vec<(&str, &[&str], Vec<Node>, &str, Option<Option<&str>>)> = vec![
        ("the module itself", &[], vec![], "", None),
        ("its function", &["check"], vec![check("f", "check", NodeKind::Function)], "", Some(Some("f"))),
        ("a method before a function", &["check"], vec![check("f", "check", NodeKind::Function), check("m", "M::check", NodeKind::Method)], "", Some(Some("m"))),
        ("the owner's", &["Other", "check"], vec![check("m", "M::check", NodeKind::Method), check("o", "Other::check", NodeKind::Method)], "", Some(Some("o"))),
        ("exported under the name", &["check"], vec![phase.clone()], "local function check_phase() end\nreturn { check = check_phase }", Some(Some("phase"))),
        ("an export in comments is not one", &["check"], vec![phase.clone()], "--[==[ ]] check = check_phase, ]==]\n-- check = check_phase", Some(None)),
        ("exported through a local", &["split"], vec![s_local], "local s = require('s')\nreturn { split = s.splitn }", Some(Some("s-splitn"))),
        ("its own alias", &["splitn"], vec![s_alias], "local splitn = require('s').splitn", Some(Some("s-splitn"))),
        ("its global", &["VERSION"], vec![global], "VERSION = 1", Some(Some("version"))),
        ("nothing", &["absent"], vec![], "", Some(None)),
        ("a cycle of re-exports", &["back"], vec![at("m-s", NodeKind::Variable, "s", "s", MODULE, 1, Some("= require('s')"))], "local s = require('s')\nreturn { back = s.back }", Some(None)),
    ];
    for (case, path, nodes, text, expected) in cases {
        assert_eq!(member(path, nodes, text), expected.map(|f| f.map(String::from)), "{case}");
    }
}

