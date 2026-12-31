// codechi:test rit
//! `match_object_path_member`: the nearest same-file holder the call sees (fork name-matcher.ts:16099-16129).

use super::match_object_path_member::match_object_path_member;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind};

const SOURCE: &str = "const App = { init() {} };\nfunction run() {\n  const App = { start() {} };\n  App.start();\n  App.init();\n}\nApp.init();\n";

fn at(id: &str, kind: NodeKind, qn: &str, file: &str, (sl, sc): (u32, u32), (el, ec): (u32, u32)) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(id, kind, name, qn, file, Language::Javascript, sl);
    (n.end_line, n.start_column, n.end_column) = (el, sc, ec);
    n
}

/// `None`: no holder of the path; `Some(None)`: holders, no member reached; `Some(Some(id))`: the member.
#[test]
fn zut_match_object_path_member_takes_the_nearest_visible_holder() {
    let mut ctx = context_of(vec![
        at("app.js", NodeKind::File, "app.js", "app.js", (1, 0), (7, 11)),
        at("App", NodeKind::Constant, "App", "app.js", (1, 6), (1, 25)),
        at("init", NodeKind::Function, "App::init", "app.js", (1, 14), (1, 23)),
        at("run", NodeKind::Function, "run", "app.js", (2, 0), (6, 1)),
        at("inner-App", NodeKind::Constant, "run::App", "app.js", (3, 8), (3, 28)),
        at("start", NodeKind::Function, "run::App::start", "app.js", (3, 16), (3, 26)),
        at("Lib", NodeKind::Constant, "Lib", "lib.js", (1, 6), (1, 24)),
        at("go", NodeKind::Function, "Lib::go", "lib.js", (1, 14), (1, 21)),
    ]);
    ctx.add_file("app.js", SOURCE);
    ctx.add_file("lib.js", "const Lib = { go() {} };\n");
    for (path, member, from, (line, column), expected) in [
        ("App", "init", "app.js", (7, 0), Some(Some("init"))),
        ("App", "start", "run", (4, 2), Some(Some("start"))),
        ("App", "init", "run", (5, 2), Some(None)),
        ("App", "gone", "app.js", (7, 0), Some(None)),
        ("Lib", "go", "app.js", (7, 0), Some(None)),
        ("Missing", "go", "app.js", (7, 0), None),
    ] {
        let mut r = uref(from, &format!("{path}.{member}"), EdgeKind::Calls.into(), "app.js", Language::Javascript, line);
        r.column = column;
        let answer = match_object_path_member(path, member, &r, &ctx, &JsImportResolver::new())
            .map(|hit| hit.map(|h| (h.target_node_id, h.confidence, h.resolved_by)));
        let expected = expected.map(|hit| hit.map(|id| (id.to_owned(), 0.85, ResolvedBy::InstanceMethod)));
        assert_eq!(answer, expected, "{path}.{member} from {from} at {line}:{column}");
    }
}
