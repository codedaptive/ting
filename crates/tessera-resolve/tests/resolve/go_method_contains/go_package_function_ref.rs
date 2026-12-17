//! A Go `pkg.Member` function value resolves to the exported function in the import's own directory, never one in a
//! subdirectory or an unexported one (fork `matchMemberFunctionRef`, `src/resolution/name-matcher.ts:296-329`).

use super::Indexed;
use shared_model::{EdgeKind, Language, ReferenceKind};

const MAIN: &str = r#"package main
import "example.com/chi/middleware"
func main() {
    r.Use(middleware.RequestID)
    r.Use(middleware.Logger)
    r.Use(middleware.helper)
}
"#;

fn index(label: &str) -> Indexed {
    let extracted = extract_base::kernel_parse::extract_file("main.go", MAIN, Language::Go).unwrap();
    let main = extracted.nodes.iter().find(|node| node.name == "main").unwrap();
    for name in ["middleware.RequestID", "middleware.Logger", "middleware.helper"] {
        assert!(
            extracted.unresolved_references.iter().any(|reference| {
                reference.from_node_id == main.id
                    && reference.reference_name == name
                    && reference.reference_kind == ReferenceKind::FunctionRef
            }),
            "missing function_ref {name}: {:?}",
            extracted.unresolved_references
        );
    }
    Indexed::new(
        label,
        &[
            ("go.mod", "module example.com/chi\n\ngo 1.21\n"),
            ("main.go", MAIN),
            ("middleware/request_id.go", "package middleware\nfunc RequestID() {}\n"),
            ("middleware/sub/x.go", "package sub\nfunc Logger() {}\n"),
            ("middleware/helper.go", "package middleware\nfunc helper() {}\n"),
        ],
    )
}

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_go_package_function_ref_resolves_exported_function", || {
        let index = index("go-package-function-ref-exported");
        let target = index.named("middleware/request_id.go", "RequestID");
        let edges = index.outgoing("main.go", "main", EdgeKind::References);
        let edge = edges.iter().find(|(_, node)| node.id == target.id);
        assert!(edge.is_some(), "missing main -> RequestID References edge: {edges:?}");
        let metadata = edge.unwrap().0.metadata.as_ref().unwrap();
        assert_eq!(metadata["resolvedBy"], "function-ref");
        assert_eq!(metadata["confidence"], 0.9);
        assert_eq!(metadata["refName"], "middleware.RequestID");
        assert_eq!(metadata["refKind"], "function_ref");
        assert_eq!(metadata["fnRef"], true);
    }),
    ("zit_go_package_function_ref_rejects_subdirectory_and_unexported", || {
        let index = index("go-package-function-ref-rejected");
        let edges = index.outgoing("main.go", "main", EdgeKind::References);
        for (file, name) in [("middleware/sub/x.go", "Logger"), ("middleware/helper.go", "helper")] {
            let target = index.named(file, name);
            assert!(edges.iter().all(|(_, node)| node.id != target.id), "unexpected {name} edge: {edges:?}");
        }
    }),
];
