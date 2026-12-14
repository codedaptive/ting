//! `object_literal_property`: the fork's undefined / null / property answers (name-matcher.ts:15511-15560).

use resolve_base_objects::object_literal_property;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn at(kind: NodeKind, name: &str, (sl, sc): (u32, u32), (el, ec): (u32, u32)) -> Node {
    let mut n = node(name, kind, name, name, "app.js", Language::Javascript, sl);
    (n.end_line, n.start_column, n.end_column) = (el, sc, ec);
    n
}

/// `None` is the fork's undefined, `Some(None)` its null, `Some(Some(binding))` a property.
#[test]
fn zut_object_literal_property_reads_the_own_property() {
    for (source, member, expected) in [
        ("const api = { getUser, list: fetchList, run() {}, n: 1 };", "getUser", Some(Some(Some("getUser")))),
        ("const api = { getUser, list: fetchList, run() {}, n: 1 };", "list", Some(Some(Some("fetchList")))),
        ("const api = { getUser, list: fetchList, run() {}, n: 1 };", "run", Some(Some(None))),
        ("const api = { getUser, list: fetchList, run() {}, n: 1 };", "n", Some(Some(None))),
        ("const api = { getUser, list: fetchList, run() {}, n: 1 };", "gone", Some(None)),
        ("const api = { a: f, a: g };", "a", Some(Some(Some("g")))),
        ("const api = { a, ...rest };", "a", Some(None)),
        ("const api = { ...rest, a };", "a", Some(Some(Some("a")))),
        ("const api = { [k]: 1, a };", "a", Some(Some(Some("a")))),
        ("const api = Object.freeze({ a: b });", "a", Some(Some(Some("b")))),
        ("const api = { 'quoted': x };", "quoted", Some(Some(Some("x")))),
        ("const api = { get value() { return 1; } };", "value", Some(Some(None))),
        ("const api = { async load() {} };", "load", Some(Some(None))),
        ("const api = { async: f };", "async", Some(Some(Some("f")))),
        ("const api = { a: { b: c } };", "b", Some(None)),
        ("const api = { /* b: c */ a: d };", "b", Some(None)),
        ("const api = make();", "a", None),
    ] {
        let holder = at(NodeKind::Constant, "api", (1, 6), (1, source.len() as u32));
        let mut ctx = context_of(vec![holder.clone()]);
        ctx.add_file("app.js", source);
        let answer = object_literal_property(&holder, member, &ctx).map(|p| p.map(|(binding, _)| binding));
        let expected = expected.map(|p| p.map(|binding| binding.map(str::to_owned)));
        assert_eq!(answer, expected, "{member} in {source}");
    }
}

#[test]
fn zut_object_literal_property_contains_nodes_in_its_text() {
    let source = "const App = {\n  load() { return 1; },\n  init: function () { const load = 2; },\n};\n";
    let holder = at(NodeKind::Constant, "App", (1, 6), (4, 1));
    let mut ctx = context_of(vec![holder.clone()]);
    ctx.add_file("app.js", source);
    let Some(Some((None, contains))) = object_literal_property(&holder, "load", &ctx) else {
        panic!("`load` is an own property with no binding");
    };
    for (start, expected) in [((2, 2), true), ((2, 9), true), ((3, 2), false), ((3, 28), false), ((1, 0), false)] {
        assert_eq!(contains(&at(NodeKind::Function, "load", start, start)), expected, "{start:?}");
    }
}
