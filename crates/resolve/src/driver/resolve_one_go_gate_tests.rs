// codechi:test rit
//! Go target-kind gate at the public resolver seam (fork index.ts:4375-4449).

use crate::driver::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const CHAIN: &str = "package chi\nimport \"net/http\"\ntype Middlewares []func(http.Handler) http.Handler\nfunc (mws Middlewares) Handler(h http.Handler) http.Handler { return h }\nfunc (mws Middlewares) HandlerFunc(h http.HandlerFunc) {}\n";
const EXAMPLE: &str = "package main\nimport \"net/http\"\ntype Handler func(w http.ResponseWriter, r *http.Request) error\n";

fn go_node(id: &str, kind: NodeKind, name: &str, qualified: &str, file: &str) -> Node {
    node(id, kind, name, qualified, file, Language::Go, 1)
}

fn project(mux: &str, nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module github.com/go-chi/chi/v5\n");
    ctx.add_file("chain.go", CHAIN);
    ctx.add_file("mux.go", mux);
    ctx.add_file("_examples/custom-handler/main.go", EXAMPLE);
    for n in nodes { ctx.add_node(n); }
    ctx
}

fn resolve(ctx: &MemoryContext, from: &str, name: &str, edge: EdgeKind, source: &str, line: u32) -> Option<String> {
    let mut r = uref(from, name, edge.into(), "mux.go", Language::Go, line);
    let text = source.lines().nth(usize::try_from(line - 1).unwrap()).unwrap();
    r.column = u32::try_from(text.find(name).unwrap()).unwrap();
    ReferenceResolver::new(ctx).resolve_one(&r).map(|found| found.target_node_id)
}

#[test]
fn parameter_external_handlerfunc_rejects_method() {
    // Fork index.ts:4429-4431; name-matcher.ts:3190-3215.
    let src = "package chi\nimport \"net/http\"\nfunc serve(h http.HandlerFunc) {}\n";
    let ctx = project(src, vec![
        go_node("caller", NodeKind::Function, "serve", "serve", "mux.go"),
        go_node("method", NodeKind::Method, "HandlerFunc", "Middlewares::HandlerFunc", "chain.go"),
    ]);
    assert_eq!(resolve(&ctx, "caller", "HandlerFunc", EdgeKind::References, src, 3), None);
}

#[test]
fn struct_field_external_handler_rejects_method_and_other_package_type() {
    // Fork index.ts:4429-4431; name-matcher.ts:3190-3215.
    let src = "package chi\nimport \"net/http\"\ntype Mux struct { handler http.Handler }\n";
    let ctx = project(src, vec![
        go_node("mux", NodeKind::Struct, "Mux", "Mux", "mux.go"),
        go_node("method", NodeKind::Method, "Handler", "Middlewares::Handler", "chain.go"),
        go_node("example", NodeKind::TypeAlias, "Handler", "Handler", "_examples/custom-handler/main.go"),
    ]);
    assert_eq!(resolve(&ctx, "mux", "Handler", EdgeKind::References, src, 3), None);
}

#[test]
fn struct_field_external_handler_keeps_other_package_type_alone() {
    // Fork name-matcher.ts:3212: a TYPE answer written through an import (`isType && !bare`) is kept by the
    // type-position gate. The fork drops `http.Handler` -> another package's type in isVisibleAcrossFiles' Go
    // branch (name-matcher.ts:4194-4200), a visibility rule that is not part of this gate.
    let src = "package chi\nimport \"net/http\"\ntype Mux struct { handler http.Handler }\n";
    let ctx = project(src, vec![
        go_node("mux", NodeKind::Struct, "Mux", "Mux", "mux.go"),
        go_node("example", NodeKind::TypeAlias, "Handler", "Handler", "_examples/custom-handler/main.go"),
    ]);
    let mut r = uref("mux", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    r.column = 31;
    let found = ResolvedRef::new(&r, "example", 0.8, ResolvedBy::ExactMatch);
    let kept = ReferenceResolver::new(&ctx).gate_go_target_kind(Some(found), &r);
    assert_eq!(kept.map(|k| k.target_node_id).as_deref(), Some("example"));
}

#[test]
fn bare_same_package_field_type_is_kept() {
    // Fork name-matcher.ts:3205-3209, 3212.
    let src = "package chi\ntype Mux struct { tree *node }\ntype node struct {}\n";
    let ctx = project(src, vec![
        go_node("mux", NodeKind::Struct, "Mux", "Mux", "mux.go"),
        go_node("node", NodeKind::Struct, "node", "node", "mux.go"),
    ]);
    assert_eq!(resolve(&ctx, "mux", "node", EdgeKind::References, src, 2).as_deref(), Some("node"));
}

#[test]
fn bare_field_type_retargets_other_package_to_own_package() {
    // Fork name-matcher.ts:3212-3214.
    let src = "package chi\ntype Mux struct { tree *node }\n";
    let mut ctx = project(src, vec![
        go_node("mux", NodeKind::Struct, "Mux", "Mux", "mux.go"),
        go_node("foreign", NodeKind::Struct, "node", "node", "_examples/custom-handler/main.go"),
        go_node("own", NodeKind::Struct, "node", "node", "tree.go"),
    ]);
    ctx.add_file("tree.go", "package chi\ntype node struct {}\n");
    assert_eq!(resolve(&ctx, "mux", "node", EdgeKind::References, src, 2).as_deref(), Some("own"));
}

#[test]
fn chained_call_tail_rejects_type() {
    // Fork index.ts:4387-4388.
    let src = "package chi\nfunc run() { x.Get().Value() }\n";
    let ctx = project(src, vec![
        go_node("caller", NodeKind::Function, "run", "run", "mux.go"),
        go_node("type", NodeKind::Struct, "Value", "Value", "chain.go"),
    ]);
    assert_eq!(resolve(&ctx, "caller", "Value", EdgeKind::Calls, src, 2), None);
}

#[test]
fn locally_bound_bare_call_does_not_call_package_init() {
    // Fork index.ts:4375-4376; name-matcher.ts:3404-3406.
    let src = "package chi\nfunc run() {\n  init := func(t int) {}\n  init(1)\n}\n";
    let ctx = project(src, vec![
        go_node("caller", NodeKind::Function, "run", "run", "mux.go"),
        go_node("package-init", NodeKind::Function, "init", "init", "chain.go"),
    ]);
    assert_eq!(resolve(&ctx, "caller", "init", EdgeKind::Calls, src, 4), None);
}

#[test]
fn typescript_reference_to_method_is_unchanged() {
    // Fork index.ts:4429-4431 limits the type-position gate to Go.
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "class C { handler() {} }\nfunction use() { handler }\n");
    ctx.add_node(node("caller", NodeKind::Function, "use", "use", "a.ts", Language::Typescript, 2));
    ctx.add_node(node("method", NodeKind::Method, "handler", "C::handler", "a.ts", Language::Typescript, 1));
    let r = uref("caller", "handler", EdgeKind::References.into(), "a.ts", Language::Typescript, 2);
    assert_eq!(ReferenceResolver::new(&ctx).resolve_one(&r).map(|m| m.target_node_id).as_deref(), Some("method"));
}

#[test]
fn route_reference_remains_a_value() {
    // Fork index.ts:4429-4431 excludes routes from type positions.
    let src = "package chi\nfunc route() { handler }\n";
    let ctx = project(src, vec![
        go_node("route", NodeKind::Route, "route", "route", "mux.go"),
        go_node("method", NodeKind::Method, "handler", "Mux::handler", "chain.go"),
    ]);
    assert_eq!(resolve(&ctx, "route", "handler", EdgeKind::References, src, 2).as_deref(), Some("method"));
}
