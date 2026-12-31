// codechi:test rit
//! What a Lua alias's right-hand side names. Expected values from fork name-matcher.ts:2510-2611.

use super::lua_alias_expr::lua_alias_expr;
use super::LuaMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, Node, NodeKind};

const SITE: &str = "kong/plugins/x.lua";

fn named(id: &str, kind: NodeKind, name: &str, qualified: &str, path: &str, line: u32) -> Node {
    node(id, kind, name, qualified, path, Language::Lua, line)
}

/// A project with a module `utils` (its `select` function), a `local utils = require('utils')` on line 1 of the
/// site, kong's patched `ngx.sleep`, a spec's stand-in `ngx.get_phase`, and the host table method
/// `Response::clear_header`.
fn answer(written: &str) -> Option<Option<String>> {
    let mut utils = named("utils-var", NodeKind::Variable, "utils", "utils", SITE, 1);
    utils.signature = Some("= require('utils')".into());
    let mut ctx = context_of(vec![
        named("site-file", NodeKind::File, "x.lua", SITE, SITE, 1),
        named("utils-file", NodeKind::File, "utils.lua", "kong/utils.lua", "kong/utils.lua", 1),
        utils,
        named("select", NodeKind::Function, "select", "select", "kong/utils.lua", 3),
        named("sleep", NodeKind::Function, "sleep", "ngx.sleep", "kong/globalpatches.lua", 9),
        named("phase", NodeKind::Function, "get_phase", "ngx.get_phase", "spec/helpers.lua", 4),
        named("clear", NodeKind::Method, "clear_header", "Response::clear_header", "kong/pdk/response.lua", 7),
    ]);
    ctx.add_file(SITE, "local utils = require('utils')\n\nlocal x = 1");
    ctx.add_file("kong/utils.lua", "");
    lua_alias_expr(written, SITE, 3, "x", &ctx, &LuaMemo::default(), 0).map(|found| found.map(|n| n.id))
}

#[test]
fn zut_lua_alias_expr() {
    for (written, expected) in [
        ("= require('utils').select", Some(Some("select"))),
        ("= require \"utils\" . select", Some(Some("select"))),
        ("= reload_module('utils').select", Some(Some("select"))),
        ("= require('utils')", None),
        ("= require('cjson').encode", Some(None)),
        ("= require('utils\").select", None),
        ("= utils.select", Some(Some("select"))),
        ("= utils", None),
        ("= type", Some(None)),
        ("= other", None),
        ("= string.byte", Some(None)),
        ("= string.a.b", None),
        ("= ngx.sleep", Some(Some("sleep"))),
        ("= ngx.get_phase", Some(None)),
        ("= kong.response.clear_header", Some(Some("clear"))),
        ("= kong.request.clear_header", None),
        ("= 1 + 2", None),
    ] {
        assert_eq!(answer(written), expected.map(|found| found.map(String::from)), "{written}");
    }
}
