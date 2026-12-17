// codechi:test rit
//! The fork's Go standard-library package gate (index.ts:3830-3846).

use super::go::GoMemo;
use super::is_go_stdlib_dropped_call::is_go_stdlib_dropped_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// A module `example.com/p` whose `main.go` is `source`, with the project packages `fmt` (a project package named
/// like the standard library's) and `balancer` (declaring the interface `ConfigParser`) and the `main` package's
/// struct `Context`.
fn gated(source: &str, name: &str, kind: EdgeKind, line: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("main.go", source);
    ctx.add_file("fmt/fmt.go", "package fmt\nfunc Println() {}\n");
    ctx.add_file("balancer/balancer.go", "package balancer\ntype ConfigParser interface{ ParseConfig() }\n");
    ctx.add_file("context.go", "package main\ntype Context struct{}\n");
    ctx.add_node(node("parser", NodeKind::Interface, "ConfigParser", "ConfigParser", "balancer/balancer.go", Language::Go, 2));
    ctx.add_node(node("context", NodeKind::Struct, "Context", "Context", "context.go", Language::Go, 2));
    let mut r = uref("run", name, kind.into(), "main.go", Language::Go, line);
    r.column = 1;
    is_go_stdlib_dropped_call(&r, &ctx, &GoMemo::default())
}

#[test]
fn zut_go_stdlib_package_reference_is_dropped_unless_the_project_owns_the_name() {
    // index.ts:3830-3846; isGoProjectPackage :3733-3737; isGoAssertedLocal name-matcher.ts:26174;
    // isGoProjectLocalCall :26208.
    let rows: [(&str, &str, &str, EdgeKind, u32, bool); 6] = [
        ("no local", "package main\nimport \"fmt\"\nfunc run(x int) {\n\tfmt.Println(x)\n}\n", "fmt.Println", EdgeKind::Calls, 4, true),
        (
            "first segment of a longer name",
            "package main\nimport \"net/http\"\nfunc run() {\n\thttp.DefaultClient.Do(nil)\n}\n",
            "http.DefaultClient.Do",
            EdgeKind::Calls,
            4,
            true,
        ),
        (
            "project package imported as fmt",
            "package main\nimport \"example.com/p/fmt\"\nfunc run() {\n\tfmt.Println()\n}\n",
            "fmt.Println",
            EdgeKind::Calls,
            4,
            false,
        ),
        (
            "parameter holding a project type",
            "package main\nfunc run(context *Context) {\n\tcontext.Abort()\n}\n",
            "context.Abort",
            EdgeKind::Calls,
            3,
            false,
        ),
        (
            "local asserted to a project type, not a call",
            "package main\nimport \"example.com/p/balancer\"\nfunc run(b any) {\n\tparser, ok := b.(balancer.ConfigParser)\n\t_ = ok\n\tf := parser.ParseConfig\n}\n",
            "parser.ParseConfig",
            EdgeKind::References,
            6,
            false,
        ),
        (
            "local holding a project function's value",
            "package main\nfunc newFormatter() *formatter { return nil }\nfunc run() {\n\tfmt := newFormatter()\n\tfmt.Println()\n}\n",
            "fmt.Println",
            EdgeKind::Calls,
            5,
            false,
        ),
    ];
    let got: Vec<(&str, bool)> = rows.iter().map(|(label, source, name, kind, line, _)| (*label, gated(source, name, *kind, *line))).collect();
    let want: Vec<(&str, bool)> = rows.iter().map(|(label, _, _, _, _, want)| (*label, *want)).collect();
    assert_eq!(got, want);
}
