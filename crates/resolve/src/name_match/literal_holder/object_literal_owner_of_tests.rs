// codechi:test rit
//! `object_literal_owner_of`: a literal's direct member has its holder; a function in a block below the literal, or
//! under no object-literal holder, has none.

use super::object_literal_owner_of::object_literal_owner_of;
use ::resolve_base::test_support::{context_of, node};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn at(kind: NodeKind, qn: &str, language: Language, (sl, sc): (u32, u32), (el, ec): (u32, u32)) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, "app.js", language, sl);
    (n.end_line, n.start_column, n.end_column) = (el, sc, ec);
    n
}

#[test]
fn zut_object_literal_owner_of_members_and_nested_functions() {
    let mut app = at(NodeKind::Constant, "App", Language::Javascript, (1, 6), (4, 1));
    app.signature = Some("= {".into());
    let mut not_literal = at(NodeKind::Constant, "make", Language::Javascript, (6, 6), (6, 35));
    not_literal.signature = Some("= build(function f() {})".into());
    let load = at(NodeKind::Function, "App::load", Language::Javascript, (2, 2), (2, 22));
    let inner = at(NodeKind::Function, "App::inner", Language::Javascript, (3, 10), (3, 29));
    let f = at(NodeKind::Function, "make::f", Language::Javascript, (6, 19), (6, 34));
    let python = at(NodeKind::Function, "App::load", Language::Python, (2, 2), (2, 22));
    let top = at(NodeKind::Function, "run", Language::Javascript, (5, 0), (5, 17));
    let mut ctx = context_of(vec![app, not_literal, load.clone(), inner.clone(), f.clone(), top.clone()]);
    ctx.add_file(
        "app.js",
        "const App = {\n  load() { return 1; },\n  run() { function inner() {} }\n};\nfunction run() {}\nconst make = build(function f() {});\n",
    );
    for (n, expected) in [(&load, Some("App")), (&inner, None), (&f, None), (&python, None), (&top, None)] {
        let owner = object_literal_owner_of(n, &ctx).map(|o| o.id);
        assert_eq!(owner.as_deref(), expected, "{} {:?}", n.qualified_name, n.language);
    }
}
