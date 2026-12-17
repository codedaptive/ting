// codechi:test rit
//! A Go call through a parameter or local named like a standard-library package, read through the Go receiver step
//! (fork name-matcher.ts:24510-24515, :26235-26253).

use crate::name_match::ExactNameMemo;
use crate::driver::go::GoMemo;
use crate::name_match::match_receiver::match_receiver;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

const MAIN: &str = "package main\n\ntype Context struct{}\n\nfunc (c *Context) Abort() {}\n\n\
type Table struct{}\n\nfunc (t *Table) Print() {}\n\nfunc newPrinter() *Table { return nil }\n\n\
func newTLS() int { return 0 }\n\n\
func f(context *Context) {\n\tcontext.Abort()\n}\n\n\
func g() {\n\tprinter := newPrinter()\n\tprinter.Print()\n\ttls := newTLS()\n\ttls.Run()\n\ttls.String()\n}\n";

const OTHER: &str = "package other\n\ntype Job struct{}\n\nfunc (j *Job) Run() {}\n\nfunc (j *Job) String() string { return \"\" }\n";

/// `main.go`, whose `f` and `g` make the calls, and a package `other` declaring the project's one `Run` and `String`.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("main.go", MAIN);
    ctx.add_file("other/other.go", OTHER);
    use NodeKind::{Function, Method, Struct};
    let (m, o) = ("main.go", "other/other.go");
    let rows = [
        ("context", Struct, "Context", m, 3, 3, ""),
        ("context_abort", Method, "Context::Abort", m, 5, 5, "()"),
        ("table", Struct, "Table", m, 7, 7, ""),
        ("table_print", Method, "Table::Print", m, 9, 9, "()"),
        ("new_printer", Function, "newPrinter", m, 11, 11, "() *Table"),
        ("new_tls", Function, "newTLS", m, 13, 13, "() int"),
        ("f", Function, "f", m, 15, 17, "(context *Context)"),
        ("g", Function, "g", m, 19, 25, "()"),
        ("job", Struct, "Job", o, 3, 3, ""),
        ("job_run", Method, "Job::Run", o, 5, 5, "()"),
        ("job_string", Method, "Job::String", o, 7, 7, "() string"),
    ];
    for (id, kind, qualified, file, line, end, signature) in rows {
        let name = qualified.rsplit("::").next().unwrap_or(qualified);
        let mut n = node(id, kind, name, qualified, file, Language::Go, line);
        n.end_line = end;
        n.signature = (!signature.is_empty()).then(|| signature.to_string());
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn zut_match_go_stdlib_named_local_call() {
    let ctx = project();
    let rows: [(&str, &str, &str, u32, Option<(&str, f64)>); 4] = [
        ("a parameter of a project type", "f", "context.Abort", 16, Some(("context_abort", 0.9))),
        ("a value a function of the package hands out", "g", "printer.Print", 21, Some(("table_print", 0.8))),
        ("its package declares no such method: the project's lone one", "g", "tls.Run", 23, Some(("job_run", 0.7))),
        ("its package declares no such method: a standard name", "g", "tls.String", 24, None),
    ];
    for (label, from, name, line, want) in rows {
        let mut r = uref(from, name, EdgeKind::Calls.into(), "main.go", Language::Go, line);
        r.column = 1;
        let got = match_receiver(&r, &ctx, &ExactNameMemo::default(), &SwiftMemo::default(), None, &JsImportResolver::new(), &GoMemo::default());
        let got = got.map(|m| (m.target_node_id, m.confidence));
        assert_eq!(got.as_ref().map(|(id, c)| (id.as_str(), *c)), want, "{label}");
    }
}
