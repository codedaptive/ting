// codechi:test rit
//! A Go call on an indexed element (fork `matchGoIndexedCall`, name-matcher.ts:26860-26917).

use super::match_go_indexed_call::match_go_indexed_call;
use super::GoMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

/// Each call's chain starts at column 1 (after the tab) of lines 12-15. `Store` and `Local` both have an `Exec`.
const MAIN: &str = "package main\n\ntype Store struct{}\n\nfunc (s *Store) Exec() {}\n\n\
type Local struct{}\n\nfunc (l *Local) Exec() {}\n\n\
func run(xs []*Store, f func() []*Store) {\n\
\txs[0].Exec()\n\
\txs.Exec()\n\
\tExec(xs[0].y)\n\
\tf()[0].Exec()\n}\n";

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("main.go", MAIN);
    use NodeKind::{File, Function, Method, Struct};
    for (id, kind, qualified, lines, column, signature) in [
        ("main_file", File, "main.go", (1, 16), 0, ""),
        ("store", Struct, "Store", (3, 3), 5, ""),
        ("store_exec", Method, "Store::Exec", (5, 5), 16, "()"),
        ("local", Struct, "Local", (7, 7), 5, ""),
        ("local_exec", Method, "Local::Exec", (9, 9), 16, "()"),
        ("run", Function, "run", (11, 16), 5, "(xs []*Store, f func() []*Store)"),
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
fn zut_match_go_indexed_call() {
    let (ctx, go) = (project(), GoMemo::default());
    // `None` is the fork's undefined (not on an indexed element, or not typed), `Some(None)` its null; an edge is
    // `goMethodOnElement`'s, at 0.9 'instance-method' (fork :26985).
    let by = ResolvedBy::InstanceMethod;
    let rows: [(&str, &str, u32, Option<Option<(&str, f64, ResolvedBy)>>); 4] = [
        ("the element type's method, over its namesake", "Exec", 12, Some(Some(("store_exec", 0.9, by)))),
        ("no `].` on the line", "Exec", 13, None),
        ("a call written at its own name", "Exec", 14, None),
        ("a receiver that can't be typed", "Exec", 15, None),
    ];
    let mut failures = Vec::new();
    for (label, name, line, want) in rows {
        let mut r = uref("run", name, EdgeKind::Calls.into(), "main.go", Language::Go, line);
        r.column = 1;
        let got = match_go_indexed_call(&r, &ctx, &go);
        let got = got.as_ref().map(|found| found.as_ref().map(|f| (f.target_node_id.as_str(), f.confidence, f.resolved_by)));
        if got != want {
            failures.push(format!("{label}: expected {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
