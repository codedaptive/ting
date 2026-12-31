// codechi:test rit
//! A Go call through a type assertion (fork `matchGoAssertedCall`, name-matcher.ts:26050-26068).

use super::match_go_asserted_call::match_go_asserted_call;
use super::GoMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

/// Each call's chain starts at column 1 (after the tab) of lines 14-17. `T` and `U` both have a `Get`.
const MAIN: &str = "package main\n\nimport \"net/http\"\n\ntype T struct{ y any }\n\n\
func (t *T) Get() *T { return t }\n\ntype U struct{}\n\nfunc (u *U) Get() {}\n\n\
func run(x any, w any) {\n\
\tx.(*U).Get()\n\
\tw.(http.Flusher).Flush()\n\
\tx.Get()\n\
\tx.(*T).Get().y.(*U).Get()\n}\n";

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("main.go", MAIN);
    use NodeKind::{File, Function, Method, Struct};
    for (id, kind, qualified, lines, column, signature) in [
        ("main_file", File, "main.go", (1, 18), 0, ""),
        ("t", Struct, "T", (5, 5), 5, ""),
        ("t_get", Method, "T::Get", (7, 7), 12, "() *T"),
        ("u", Struct, "U", (9, 9), 5, ""),
        ("u_get", Method, "U::Get", (11, 11), 12, "()"),
        ("run", Function, "run", (13, 18), 5, "(x any, w any)"),
    ] {
        let name = qualified.rsplit("::").next().unwrap_or(qualified);
        let mut n = node(id, kind, name, qualified, "main.go", Language::Go, lines.0);
        n.end_line = lines.1;
        n.start_column = column;
        n.signature = (!signature.is_empty()).then(|| signature.to_string());
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_match_go_asserted_call() {
    let (ctx, go) = (project(), GoMemo::default());
    // `None` is the fork's undefined (not made through an assertion), `Some(None)` its null; an edge is at 0.9
    // 'instance-method' (fork :26068).
    let by = ResolvedBy::InstanceMethod;
    let rows: [(&str, &str, u32, Option<Option<(&str, f64, ResolvedBy)>>); 4] = [
        ("an asserted project type's method, over its namesake", "Get", 14, Some(Some(("u_get", 0.9, by)))),
        ("an asserted outside type", "Flush", 15, Some(None)),
        ("no assertion on the line", "Get", 16, None),
        ("two links of the name after assertions: the first's type", "Get", 17, Some(Some(("t_get", 0.9, by)))),
    ];
    let mut failures = Vec::new();
    for (label, name, line, want) in rows {
        let mut r = uref("run", name, EdgeKind::Calls.into(), "main.go", Language::Go, line);
        r.column = 1;
        let got = match_go_asserted_call(&r, &ctx, &go);
        let got = got.as_ref().map(|found| found.as_ref().map(|f| (f.target_node_id.as_str(), f.confidence, f.resolved_by)));
        if got != want {
            failures.push(format!("{label}: expected {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
