// codechi:test rit
//! A Go call on a receiver the extractor keeps no name for (fork `matchGoChainedCall`, name-matcher.ts:26939-26961).

use super::match_go_chained_call::match_go_chained_call;
use super::GoMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

/// Each call's chain starts at column 1 (after the tab) of lines 10-13.
const MAIN: &str = "package main\n\nimport (\n\t\"net/http\"\n\n\t\"example.com/p/chi\"\n)\n\n\
func run(r *http.Request) {\n\
\tchi.NewRouter().With(1).Get()\n\
\tr.Context().Value()\n\
\tF()\n\
\tnobody().Get()\n}\n\nfunc F() {}\n";

/// `With` returns a `*Route`, not the `*Mux` it is called on: both have a `Get`.
const CHI: &str = "package chi\n\ntype Mux struct{}\n\ntype Route struct{}\n\nfunc NewRouter() *Mux { return nil }\n\n\
func (m *Mux) With(x int) *Route { return nil }\n\nfunc (m *Mux) Get() {}\n\nfunc (r *Route) Get() {}\n";

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("main.go", MAIN);
    ctx.add_file("chi/mux.go", CHI);
    use NodeKind::{File, Function, Method, Struct};
    let (m, c) = ("main.go", "chi/mux.go");
    for (id, kind, qualified, file, lines, column, signature) in [
        ("main_file", File, "main.go", m, (1, 16), 0, ""),
        ("run", Function, "run", m, (9, 14), 5, "(r *http.Request)"),
        ("f", Function, "F", m, (16, 16), 5, "()"),
        ("chi_file", File, "mux.go", c, (1, 13), 0, ""),
        ("mux", Struct, "Mux", c, (3, 3), 5, ""),
        ("route", Struct, "Route", c, (5, 5), 5, ""),
        ("new_router", Function, "NewRouter", c, (7, 7), 5, "() *Mux"),
        ("with", Method, "Mux::With", c, (9, 9), 14, "(x int) *Route"),
        ("mux_get", Method, "Mux::Get", c, (11, 11), 14, "()"),
        ("route_get", Method, "Route::Get", c, (13, 13), 16, "()"),
    ] {
        let name = qualified.rsplit("::").next().unwrap_or(qualified);
        let mut n = node(id, kind, name, qualified, file, Language::Go, lines.0);
        n.end_line = lines.1;
        n.start_column = column;
        n.signature = (!signature.is_empty()).then(|| signature.to_string());
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_match_go_chained_call() {
    let (ctx, go) = (project(), GoMemo::default());
    // `None` is the fork's undefined (not a chain link), `Some(None)` its null; an edge is `goMethodOnElement`'s, at
    // 0.9 'instance-method' (fork :26985).
    let by = ResolvedBy::InstanceMethod;
    let rows: [(&str, &str, u32, Option<Option<(&str, f64, ResolvedBy)>>); 4] = [
        ("a later fluent link, on the type the link before returns", "Get", 10, Some(Some(("route_get", 0.9, by)))),
        ("a call's result of an outside type", "Value", 11, Some(None)),
        ("a call written at its own name", "F", 12, None),
        ("a receiver that can't be typed", "Get", 13, Some(None)),
    ];
    let mut failures = Vec::new();
    for (label, name, line, want) in rows {
        let mut r = uref("run", name, EdgeKind::Calls.into(), "main.go", Language::Go, line);
        r.column = 1;
        let got = match_go_chained_call(&r, &ctx, &go);
        let got = got.as_ref().map(|found| found.as_ref().map(|f| (f.target_node_id.as_str(), f.confidence, f.resolved_by)));
        if got != want {
            failures.push(format!("{label}: expected {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
