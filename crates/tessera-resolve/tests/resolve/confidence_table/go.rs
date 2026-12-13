//! Go import and receiver confidence cases through a real index.

use super::{check, store_found, Row};

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_confidence_go", || {
        let rows: &[Row] = &[
            Row {
                method: "FR", case: "Go asserted receiver method value", value: 0.9, by: "function-ref",
                fork: "NM:335", rust: "r/name_match/method_call/go_member_function_ref.rs:36",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype Store struct{}\nfunc (s *Store) Save() {}\nfunc Use(x any) {\n  v, ok := x.(*Store)\n  _ = ok\n  register(v.Save)\n}\n")],
                from: "pkg.go", target: "Store::Save", imports: false,
            },
            Row {
                method: "FR", case: "Go unique receiver type method value", value: 0.9, by: "function-ref",
                fork: "NM:347", rust: "r/name_match/method_call/go_member_function_ref.rs:61",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype Store struct{}\nfunc (s *Store) Save() {}\nfunc Use() { register(Store.Save) }\n")],
                from: "pkg.go", target: "Store::Save", imports: false,
            },
            Row {
                method: "FR", case: "Go unique-name member value", value: 0.8, by: "function-ref",
                fork: "NM:390", rust: "r/name_match/method_call/go_member_function_ref.rs:81",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype Widget struct{}\nfunc (w *Widget) Handle() {}\nfunc Use() { register(widget.Handle) }\n")],
                from: "pkg.go", target: "Widget::Handle", imports: false,
            },
            Row {
                method: "IM", case: "Go method on indexed element", value: 0.9, by: "instance-method",
                fork: "NM:26985", rust: "r/driver/go/value/go_method_on_element.rs:52",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype Store struct{}\nfunc (s *Store) Exec() {}\ntype Local struct{}\nfunc (l *Local) Exec() {}\nfunc Use(xs []*Store) { xs[0].Exec() }\n")],
                from: "pkg.go", target: "Store::Exec", imports: false,
            },
            Row {
                method: "IM", case: "Go package value call", value: 0.9, by: "instance-method",
                fork: "NM:26304", rust: "r/name_match/method_call/match_go_package_value_call.rs:60",
                files: &[("go.mod", "module example.com/p\n"), ("main.go", "package main\nimport \"example.com/p/store\"\nvar lg *store.Store\nfunc run() { lg.Save() }\n"), ("store/store.go", "package store\ntype Store struct{}\nfunc (s *Store) Save() {}\n")],
                from: "main.go", target: "Store::Save", imports: false,
            },
            Row {
                method: "IM", case: "Go asserted local receiver call", value: 0.9, by: "instance-method",
                fork: "NM:24777", rust: "r/name_match/method_call/go_typed_receiver_call.rs:50",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype Store struct{}\nfunc (s *Store) Save() {}\nfunc Use(x any) {\n  v, ok := x.(*Store)\n  _ = ok\n  v.Save()\n}\n")],
                from: "pkg.go", target: "Store::Save", imports: false,
            },
            Row {
                method: "IM", case: "Go declared receiver call", value: 0.9, by: "instance-method",
                fork: "NM:24748", rust: "r/name_match/method_call/go_typed_receiver_call.rs:57",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype Store struct{}\nfunc (s *Store) Save() {}\nfunc Use(s *Store) { s.Save() }\n")],
                from: "pkg.go", target: "Store::Save", imports: false,
            },
            Row {
                method: "IM", case: "stdlib-named typed value", value: 0.9, by: "instance-method",
                fork: "NM:26242", rust: "r/name_match/method_call/match_go_stdlib_named_local_call.rs:33",
                files: &[("go.mod", "module example.com/p\n"), ("main.go", "package main\ntype Context struct{}\nfunc (c *Context) Abort() {}\nfunc f(context *Context) {\n  context.Abort()\n}\n")],
                from: "main.go", target: "Context::Abort", imports: false,
            },
            Row {
                method: "IM", case: "stdlib-named one method in origin", value: 0.8, by: "instance-method",
                fork: "NM:26249", rust: "r/name_match/method_call/match_go_stdlib_named_local_call.rs:56",
                files: &[("go.mod", "module example.com/p\n"), ("main.go", "package main\ntype Table struct{}\nfunc (t *Table) Print() {}\nfunc newPrinter() *Table { return nil }\nfunc g() {\n  printer := newPrinter()\n  printer.Print()\n}\n")],
                from: "main.go", target: "Table::Print", imports: false,
            },
            Row {
                method: "IM", case: "stdlib-named one non-standard method", value: 0.7, by: "instance-method",
                fork: "NM:26252", rust: "r/name_match/method_call/match_go_stdlib_named_local_call.rs:61",
                files: &[("go.mod", "module example.com/p\n"), ("main.go", "package main\nfunc newTLS() int { return 0 }\nfunc g() {\n  tls := newTLS()\n  tls.Run()\n}\n"), ("other/other.go", "package other\ntype Job struct{}\nfunc (j *Job) Run() {}\n")],
                from: "main.go", target: "Job::Run", imports: false,
            },
            Row {
                method: "Import", case: "Go package-qualified call", value: 0.9, by: "import",
                fork: "IR:4235", rust: "r/name_match/match_by_qualified_name/match_go_qualified.rs:27",
                files: &[("go.mod", "module github.com/go-chi/chi/v5\n"), ("chi.go", "package chi\nfunc NewRouter() {}\n"), ("example/main.go", "package main\nimport \"github.com/go-chi/chi/v5\"\nfunc main() { chi.NewRouter() }\n")],
                from: "example/main.go", target: "NewRouter", imports: false,
            },
            Row {
                method: "FR", case: "Go declared receiver method value", value: 0.9, by: "function-ref",
                fork: "NM:343", rust: "r/name_match/method_call/go_member_function_ref.rs:52",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype Mux struct{}\nfunc (mx *Mux) routeHTTP() {}\nfunc (mx *Mux) update() { register(mx.routeHTTP) }\n")],
                from: "pkg.go", target: "Mux::routeHTTP", imports: false,
            },
            Row {
                method: "IM", case: "Go asserted call", value: 0.9, by: "instance-method",
                fork: "NM:26068", rust: "r/driver/go/match_go_asserted_call.rs:34",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype T struct{}\nfunc (t *T) Get() {}\ntype U struct{}\nfunc (u *U) Get() {}\nfunc Use(x any) { x.(*T).Get() }\n")],
                from: "pkg.go", target: "T::Get", imports: false,
            },
            Row {
                method: "IM", case: "Go factory return chain", value: 0.85, by: "instance-method",
                fork: "NM:20972", rust: "r/name_match/call_chain/match_go_dotted_call_chain.rs:40",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype HeaderRouter map[string][]int\nfunc RouteHeaders() HeaderRouter { return nil }\nfunc (hr HeaderRouter) Route(h string) HeaderRouter { return hr }\ntype Other struct{}\nfunc (o Other) Route(h string) {}\nfunc Use() { RouteHeaders().Route(\"x\") }\n")],
                from: "pkg.go", target: "HeaderRouter::Route", imports: false,
            },
            Row {
                method: "IM", case: "Go field chain", value: 0.85, by: "instance-method",
                fork: "NM:29287", rust: "r/name_match/method_call/go_field_chain_call.rs:130",
                files: &[("go.mod", "module example.com/pkg\n"), ("pkg.go", "package pkg\ntype Store struct{}\nfunc (s *Store) Exec() {}\ntype Local struct{}\nfunc (l *Local) Exec() {}\ntype Target struct {\n    conn *Store\n}\nfunc (t *Target) Write() { t.conn.Exec() }\n")],
                from: "pkg.go", target: "Store::Exec", imports: false,
            },
        ];
        check(rows, store_found);
    }),
];
