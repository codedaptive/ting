//! A standard-library package qualifier must not bind a project namesake.

use super::Indexed;
use shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_go_stdlib_package_gate", || {
        let index = Indexed::new(
            "go-stdlib-package-gate",
            &[
                ("go.mod", "module example.com/project\n"),
                ("main.go", r#"package main
import "fmt"
type Formatter struct{}
func (f *Formatter) Println() {}
func stdCall(x any) { fmt.Println(x) }
func shadowed(fmt *Formatter) { fmt.Println() }
"#),
            ],
        );
        let target = index.named("main.go", "Println");
        let cases = [("package import", "stdCall", false), ("shadowing parameter", "shadowed", true)];
        let mut report = Vec::new();
        let mut failures = 0;
        for (row, source, expected) in cases {
            let edges = index.outgoing("main.go", source, EdgeKind::Calls);
            let found = edges.iter().any(|(_, node)| node.id == target.id);
            if found == expected {
                report.push(format!("PASS {row}"));
            } else {
                failures += 1;
                report.push(format!("FAIL {row}: expected edge to Println = {expected}; edges: {edges:?}"));
            }
        }
        assert_eq!(failures, 0, "{}", report.join("\n"));
    }),
];
