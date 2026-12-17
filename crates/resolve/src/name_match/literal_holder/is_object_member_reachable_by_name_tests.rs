// codechi:test rit
//! `is_object_member_reachable_by_name`: a member is named bare only through `this` in one of its object's own
//! methods, by itself as a named function expression, or by a binding destructured off its object.

use super::is_object_member_reachable_by_name::is_object_member_reachable_by_name;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn at(kind: NodeKind, qn: &str, (sl, sc): (u32, u32), (el, ec): (u32, u32)) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, "app.js", Language::Javascript, sl);
    (n.end_line, n.start_column, n.end_column) = (el, sc, ec);
    n
}

#[test]
fn zut_is_object_member_reachable_by_name_three_ways_only() {
    let mut app = at(NodeKind::Constant, "App", (1, 6), (6, 1));
    app.signature = Some("= {".into());
    let load = at(NodeKind::Function, "App::load", (2, 2), (2, 22));
    let init = at(NodeKind::Function, "App::init", (3, 2), (3, 32));
    let later = at(NodeKind::Function, "App::later", (4, 9), (4, 26));
    let again = at(NodeKind::Function, "App::again", (5, 9), (5, 38));
    let run = at(NodeKind::Function, "run", (7, 0), (7, 26));
    let mut ctx = context_of(vec![app, load.clone(), init, later, again.clone(), run.clone()]);
    ctx.add_file(
        "app.js",
        "const App = {\n  load() { return 1; },\n  init() { return this.load(); },\n  later: () => this.load(),\n  again: function again() { again(); },\n};\nfunction run() { load(); }\n",
    );
    ctx.add_file("use.js", "function go() { const { load } = App; load(); }\n");
    for (candidate, file, line, column, from, expected) in [
        (&load, "app.js", 3, 18, "App::init", true),
        (&load, "app.js", 4, 15, "App::later", false),
        (&again, "app.js", 5, 28, "App::again", true),
        (&load, "app.js", 7, 17, "run", false),
        (&load, "use.js", 1, 38, "go", true),
        (&load, "other.js", 1, 0, "x", false),
        (&run, "other.js", 1, 0, "x", true),
    ] {
        let mut r = uref(from, &candidate.name, EdgeKind::Calls.into(), file, Language::Javascript, line);
        r.column = column;
        assert_eq!(
            is_object_member_reachable_by_name(candidate, &r, &ctx),
            expected,
            "{} from {file}:{line}:{column}",
            candidate.qualified_name
        );
    }
}
