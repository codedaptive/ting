//! Confidence of function values resolved from real extracted references.

use super::{check, store_found, Row};

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_confidence_function_refs", || {
        let rows: &[Row] = &[
            Row {
                method: "FR", case: "scoped member function value", value: 0.9, by: "function-ref",
                fork: "NM:1586", rust: "r/driver/resolve_function_ref.rs:66",
                files: &[("main.cpp", "class Handler { public: static void work() {} };\nvoid run() { register_callback(&Handler::work); }\n")],
                from: "main.cpp", target: "Handler::work", imports: false,
            },
            Row {
                method: "FR", case: "bare multiple same-file candidates", value: 0.9, by: "function-ref",
                fork: "NM:1675", rust: "r/driver/resolve_function_ref.rs:174",
                files: &[("main.js", "function handle() {}\nfunction handle() {}\nfunction run() { register(handle); }\n")],
                from: "main.js", target: "handle", imports: false,
            },
            Row {
                method: "FR", case: "this member function value", value: 0.95, by: "function-ref",
                fork: "IX:4201", rust: "r/driver/resolve_function_ref/this_member_fn_ref.rs:57",
                files: &[("panel.ts", "class Panel {\n  onClick() {}\n  render() { register(this.onClick); }\n}\n")],
                from: "panel.ts", target: "Panel::onClick", imports: false,
            },
            Row {
                method: "FR", case: "Python member function value", value: 0.9, by: "function-ref",
                fork: "NM:300,305,349-354", rust: "r/python/match_python_member_function_ref.rs:38",
                files: &[("handler.py", "class Handler:\n    def execute(self):\n        return self.run\n    def run(self): pass\n")],
                from: "handler.py", target: "Handler::run", imports: false,
            },
            Row {
                method: "FR", case: "Go imported package function value", value: 0.9, by: "function-ref",
                fork: "NM:300,305", rust: "r/driver/resolve_function_ref.rs:87",
                files: &[("go.mod", "module example.com/chi\n\ngo 1.21\n"), ("main.go", "package main\nimport \"example.com/chi/middleware\"\nfunc main() { r.Use(middleware.RequestID) }\n"), ("middleware/request_id.go", "package middleware\nfunc RequestID() {}\n")],
                from: "main.go", target: "RequestID", imports: false,
            },
            Row {
                method: "FR", case: "bare same-file function value", value: 0.95, by: "function-ref",
                fork: "NM:1675", rust: "r/driver/resolve_function_ref.rs:174",
                files: &[("main.js", "function handle() {}\nfunction run() { register(handle); }\n")],
                from: "main.js", target: "handle", imports: false,
            },
            Row {
                method: "FR", case: "bare lone cross-file function value", value: 0.8, by: "function-ref",
                fork: "NM:1695", rust: "r/driver/resolve_function_ref.rs:186",
                files: &[("handler.js", "export function handle() {}\n"), ("main.js", "import { handle } from './handler.js';\nfunction run() { register(handle); }\n")],
                from: "main.js", target: "handle", imports: false,
            },
        ];
        check(rows, store_found);
    }),
];
