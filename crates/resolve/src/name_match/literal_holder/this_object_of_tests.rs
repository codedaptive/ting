// codechi:test rit
//! `this_object_of`: an object's own method has the object; an arrow member has none of its own, and one in a literal
//! written inside a method takes that method's.

use super::this_object_of::this_object_of;
use ::resolve_base::test_support::{context_of, node};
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
fn zut_this_object_of_methods_and_arrow_members() {
    let mut app = at(NodeKind::Constant, "App", (1, 6), (5, 1));
    app.signature = Some("= {".into());
    let mut o = at(NodeKind::Constant, "App::init::o", (3, 17), (3, 45));
    o.signature = Some("= { f: () => this.load() }".into());
    let load = at(NodeKind::Function, "App::load", (2, 2), (2, 22));
    let init = at(NodeKind::Function, "App::init", (3, 2), (3, 48));
    let f = at(NodeKind::Function, "App::init::o::f", (3, 26), (3, 43));
    let later = at(NodeKind::Function, "App::later", (4, 9), (4, 26));
    let run = at(NodeKind::Function, "run", (6, 0), (6, 17));
    let mut ctx = context_of(vec![app, o, load.clone(), init.clone(), f.clone(), later.clone(), run.clone()]);
    ctx.add_file(
        "app.js",
        "const App = {\n  load() { return 1; },\n  init() { const o = { f: () => this.load() }; },\n  later: () => this.load(),\n};\nfunction run() {}\n",
    );
    for (caller, expected) in [(&load, Some("App")), (&init, Some("App")), (&f, Some("App")), (&later, None), (&run, None)] {
        let object = this_object_of(caller, &ctx).map(|n| n.id);
        assert_eq!(object.as_deref(), expected, "{}", caller.qualified_name);
    }
}
