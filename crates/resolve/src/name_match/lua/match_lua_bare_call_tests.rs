// codechi:test rit
//! A bare Lua call decided before any name match. Expected values from fork name-matcher.ts:32682-32691.

use super::match_lua_bare_call::match_lua_bare_call;
use super::LuaMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const PATH: &str = "deps/json.lua";

#[test]
fn zut_match_lua_bare_call() {
    let print_fn = || node("own-print", NodeKind::Function, "print", "print", PATH, Language::Lua, 5);
    let mut byte = node("byte", NodeKind::Variable, "byte", "byte", PATH, Language::Lua, 1);
    byte.signature = Some("= string.byte".into());
    let rows: Vec<(&str, Language, EdgeKind, &str, Vec<Node>, Option<Option<&str>>)> = vec![
        ("a Lua global", Language::Lua, EdgeKind::Calls, "print", vec![], Some(None)),
        ("a Luau global", Language::Luau, EdgeKind::Calls, "typeof", vec![], Some(None)),
        ("a global the file defines", Language::Lua, EdgeKind::Calls, "print", vec![print_fn()], None),
        ("an alias of the library's", Language::Lua, EdgeKind::Calls, "byte", vec![byte], Some(None)),
        ("any other name", Language::Lua, EdgeKind::Calls, "encode", vec![], None),
        ("a dotted call", Language::Lua, EdgeKind::Calls, "string.print", vec![], None),
        ("not a call", Language::Lua, EdgeKind::References, "print", vec![], None),
        ("not Lua", Language::Python, EdgeKind::Calls, "print", vec![], None),
    ];
    for (case, language, kind, name, nodes, expected) in rows {
        let mut ctx = context_of(nodes);
        ctx.add_file(PATH, "local byte = string.byte\n\nreturn f(x)");
        let r = uref("caller", name, kind.into(), PATH, language, 3);
        let found = match_lua_bare_call(&r, &ctx, &LuaMemo::default()).map(|answer| answer.map(|m| m.target_node_id));
        assert_eq!(found, expected.map(|t| t.map(String::from)), "{case}");
    }
}
