// codechi:test rit
//! The `local name = …` a Lua line sees. Expected values from fork name-matcher.ts:2535-2562.

use super::lua_local_decl::lua_local_decl;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, Node, NodeKind};

const PATH: &str = "deps/dns.lua";

fn at(id: &str, kind: NodeKind, name: &str, start: u32, end: u32, signature: Option<&str>) -> Node {
    let mut n = node(id, kind, name, name, PATH, Language::Lua, start);
    n.end_line = end;
    n.signature = signature.map(String::from);
    n
}

fn source(lines: &[(usize, &str)]) -> String {
    let mut out = vec![""; 30];
    for &(line, text) in lines {
        out[line - 1] = text;
    }
    out.join("\n")
}

fn decl(nodes: Vec<Node>, text: &[(usize, &str)], name: &str, line: u32) -> Option<(String, Option<String>, u32)> {
    let mut ctx = context_of(nodes);
    ctx.add_file(PATH, &source(text));
    lua_local_decl(name, PATH, line, &ctx).map(|n| (n.id, n.signature, n.start_line))
}

#[test]
fn zut_lua_local_decl() {
    let fmt = |id: &str, line: u32| at(id, NodeKind::Variable, "fmt", line, line, Some("= string.format"));
    let run = at("run", NodeKind::Function, "run", 10, 20, None);
    let file = at("file", NodeKind::File, "dns.lua", 1, 30, None);
    let top = [(2, "local fmt = string.format"), (5, "local fmt = string.rep")];
    let in_fn = [(2, "local fmt = string.format"), (10, "local function run()"), (12, "  local fmt = string.byte  ")];
    let cases: Vec<(&str, Vec<Node>, &[(usize, &str)], u32, Option<(String, Option<String>, u32)>)> = vec![
        ("nearest file-level local", vec![fmt("a", 2), fmt("b", 5), run.clone()], &top, 15, Some(("b".into(), Some("= string.format".into()), 5))),
        ("one below the call is not seen", vec![fmt("a", 2), fmt("b", 5)], &top, 4, Some(("a".into(), Some("= string.format".into()), 2))),
        ("a global is not a local", vec![fmt("a", 2)], &[(2, "fmt = string.format")], 4, None),
        ("no signature", vec![at("a", NodeKind::Variable, "fmt", 2, 2, None)], &top, 4, None),
        (
            "another function's local",
            vec![fmt("a", 12), at("other", NodeKind::Function, "other", 11, 13, None)],
            &[(12, "  local fmt = string.format")],
            15,
            None,
        ),
        ("the function's own line, as the file node", vec![fmt("a", 2), run.clone(), file.clone()], &in_fn, 15, Some(("file".into(), Some("= string.byte".into()), 12))),
        ("no file node keeps the node found", vec![fmt("a", 2), run.clone()], &in_fn, 15, Some(("a".into(), Some("= string.format".into()), 2))),
        ("a node in the function wins", vec![fmt("a", 12), run.clone(), file.clone()], &in_fn, 15, Some(("a".into(), Some("= string.format".into()), 12))),
        ("the scan stops above the call", vec![run.clone(), file.clone()], &in_fn, 12, None),
    ];
    for (case, nodes, text, line, expected) in cases {
        assert_eq!(decl(nodes, text, "fmt", line), expected, "{case}");
    }
}
