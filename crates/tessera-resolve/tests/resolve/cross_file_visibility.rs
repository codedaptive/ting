//! What another file can name at all (fork `isVisibleAcrossFiles`, applied by the driver to the name match's answer):
//! the fork's minified-call-targets and prod-to-test-suite tests (their TypeScript and JavaScript halves), and a Swift
//! `private` declaration in another file (fork `PRIVATE_IS_FILE_LOCAL`; cross-file-visibility.test.ts asserts the same
//! rule for Kotlin's `private fun`).
//!
//! Not ported: prod-to-test-suite's Java `@Override` half (an annotation reference, a Java feature), and every case of
//! cross-file-visibility.test.ts, which are C, Kotlin, Go and Rust clauses. Go's export and package check itself is
//! ported (`is_go_name_visible`, fork name-matcher.ts:4139-4147 and :14667-14670); the other clauses come with their
//! languages.

use crate::support::e2e::Graph;

fn into_file(edges: &[String], base: &str) -> Vec<String> {
    let pattern = format!("({base}:");
    edges
        .iter()
        .filter(|e| e.contains(&pattern))
        .cloned()
        .collect()
}

fn suite_project() -> Graph {
    Graph::index(&[
        (
            "test/functional/entity/Record.ts",
            "export class Record {\n  id = 0;\n}\n",
        ),
        (
            "test/functional/helpers.ts",
            "export function makeFixture(): number {\n  return 1;\n}\n",
        ),
        (
            "test/functional/record.test.ts",
            "export function uses(): number {\n  return makeFixture();\n}\n",
        ),
        (
            "src/testing/stub.ts",
            "export function stubConnection(): number {\n  return 2;\n}\n",
        ),
        (
            "src/columns.ts",
            "export function toJson(values: Record<string, number>): string {\n  return JSON.stringify(values);\n}\n\nexport function connect(): number {\n  return stubConnection();\n}\n",
        ),
    ])
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_call_never_resolves_by_name_into_another_files_minified_script", || {
        let functions: Vec<String> = (0..120)
            .map(|i| format!("function f{i}(e,t){{return e+t+{i}}}"))
            .collect();
        let bundle = format!(
            "!function(){{{};function u(e){{return f1(e,2)}}}}();\n",
            functions.join(";")
        )
        .repeat(4);
        let graph = Graph::index(&[
            (
                "static/js/vendor.min.js",
                "function $(e){return document.querySelector(e)}function q(e){return $(e)}\n",
            ),
            ("static/js/bundle.js", &bundle),
            (
                "static/js/app.js",
                "function init() {\n  $(\"#edit-name\").click(function () {});\n  u(\"x\");\n}\n",
            ),
        ]);
        let calls: Vec<String> = graph
            .edges()
            .into_iter()
            .filter(|e| e.starts_with("calls ") && e.contains(" init -> "))
            .collect();
        assert!(into_file(&calls, "vendor.min.js").is_empty(), "{calls:?}");
        assert!(into_file(&calls, "bundle.js").is_empty(), "{calls:?}");
    }),
    ("rit_production_code_never_names_a_test_suites_symbol", || {
        let edges = suite_project().edges();
        assert!(into_file(&edges, "Record.ts").is_empty(), "{edges:?}");
    }),
    ("rit_shipped_test_support_stays_in_reach_and_tests_reach_each_other", || {
        let edges = suite_project().edges();
        assert_eq!(into_file(&edges, "stub.ts").len(), 1, "{edges:?}");
        assert_eq!(into_file(&edges, "helpers.ts").len(), 1, "{edges:?}");
    }),
    ("rit_another_files_private_swift_function_is_never_the_call", || {
        let graph = Graph::index(&[
            (
                "App/Prefs.swift",
                "struct Prefs {\n    func save() {}\n}\nprivate func apply() {}\n",
            ),
            ("App/Editor.swift", "func commit() {\n    apply()\n}\n"),
            (
                "App/Local.swift",
                "private func flush() {}\nfunc close() {\n    flush()\n}\n",
            ),
        ]);
        let edges = graph.edges();
        assert!(
            into_file(&edges, "Prefs.swift")
                .iter()
                .all(|e| !e.contains("-> apply")),
            "{edges:?}"
        );
        assert!(
            edges.contains(&"calls close -> flush (Local.swift:1)".to_string()),
            "{edges:?}"
        );
    }),
];
