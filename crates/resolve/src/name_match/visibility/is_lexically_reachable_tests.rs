// codechi:test rit
//! Whether a reference can reach a declaration by its scope.

use super::is_lexically_reachable::is_lexically_reachable;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn at(kind: NodeKind, qn: &str, file: &str, start: u32, end: u32, language: Language) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, file, language, start);
    n.end_line = end;
    n
}

fn from(file: &str, line: u32) -> ::resolve_base::types::UnresolvedRef {
    uref(
        "c",
        "x",
        EdgeKind::Calls.into(),
        file,
        Language::Swift,
        line,
    )
}

#[test]
fn a_function_nested_in_a_function_only_from_inside_it() {
    let f = at(
        NodeKind::Function,
        "outer",
        "a.swift",
        1,
        10,
        Language::Swift,
    );
    let join = at(
        NodeKind::Function,
        "outer::join",
        "a.swift",
        2,
        4,
        Language::Swift,
    );
    let ctx = context_of(vec![f, join.clone()]);
    assert!(is_lexically_reachable(&join, &from("a.swift", 5), &ctx));
    assert!(!is_lexically_reachable(&join, &from("a.swift", 12), &ctx));
    assert!(!is_lexically_reachable(&join, &from("b.swift", 5), &ctx));
}

#[test]
fn a_local_variable_only_from_its_body_and_members_from_anywhere() {
    let f = at(NodeKind::Function, "run", "a.swift", 1, 10, Language::Swift);
    let v = at(
        NodeKind::Variable,
        "run::buffer",
        "a.swift",
        3,
        3,
        Language::Swift,
    );
    let cls = at(NodeKind::Class, "Store", "a.swift", 20, 30, Language::Swift);
    let save = at(
        NodeKind::Method,
        "Store::save",
        "a.swift",
        21,
        25,
        Language::Swift,
    );
    let prop = at(
        NodeKind::Property,
        "Store::items",
        "a.swift",
        22,
        22,
        Language::Swift,
    );
    let ctx = context_of(vec![f, v.clone(), cls.clone(), save.clone(), prop.clone()]);
    assert!(is_lexically_reachable(&v, &from("a.swift", 4), &ctx));
    assert!(!is_lexically_reachable(&v, &from("b.swift", 4), &ctx));
    assert!(is_lexically_reachable(&cls, &from("b.swift", 1), &ctx));
    assert!(is_lexically_reachable(&save, &from("b.swift", 1), &ctx));
    assert!(is_lexically_reachable(&prop, &from("b.swift", 1), &ctx));
}

#[test]
fn c_and_cpp_nesting_is_no_scope() {
    let f = at(NodeKind::Function, "outer", "a.c", 1, 10, Language::C);
    let g = at(NodeKind::Function, "outer::g", "a.c", 2, 4, Language::C);
    let ctx = context_of(vec![f, g.clone()]);
    assert!(is_lexically_reachable(&g, &from("b.c", 5), &ctx));
}

#[test]
fn js_object_literal_members_and_path_holders_are_not_bare_names() {
    let mut users = at(NodeKind::Variable, "users", "index.js", 1, 3, Language::Javascript);
    (users.start_column, users.end_column, users.signature) = (4, 1, Some("= {".into()));
    let mut get = at(NodeKind::Function, "users::get", "index.js", 2, 2, Language::Javascript);
    (get.start_column, get.end_column) = (2, 27);
    let mut utils = at(NodeKind::Constant, "App.utils", "index.js", 5, 5, Language::Javascript);
    (utils.end_column, utils.signature) = (14, Some("= {}".into()));
    let mut global = at(NodeKind::Constant, "window.App", "index.js", 6, 6, Language::Javascript);
    (global.end_column, global.signature) = (15, Some("= {}".into()));
    let plain = at(NodeKind::Function, "get", "get.js", 1, 1, Language::Javascript);
    let mut ctx = context_of(vec![users, get.clone(), utils.clone(), global.clone(), plain.clone()]);
    ctx.add_file(
        "index.js",
        "var users = {\n  get: function(req, res){},\n};\n\nApp.utils = {};\nwindow.App = {};\n",
    );
    let call = |name: &str| {
        let mut r = uref("h", name, EdgeKind::Calls.into(), "request.js", Language::Javascript, 3);
        r.column = 14;
        r
    };
    for (candidate, name, expected) in [
        (&get, "get", false),
        (&plain, "get", true),
        (&utils, "utils", false),
        (&utils, "App.utils", true),
        (&global, "App", true),
    ] {
        assert_eq!(is_lexically_reachable(candidate, &call(name), &ctx), expected, "{} by {name}", candidate.qualified_name);
    }
}
