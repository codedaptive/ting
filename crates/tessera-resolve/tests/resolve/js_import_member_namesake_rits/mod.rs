//! Ports the fork's import-object-member namesake cases through real extraction and resolution.

use ::shared_model::EdgeKind;

use crate::support::e2e::Graph;

// Fork 4fdda779, __tests__/import-object-member-namesake.test.ts:35-45.
fn calls_from(graph: &Graph, file: &str, function: &str) -> Vec<String> {
    let source = graph
        .nodes()
        .iter()
        .find(|node| node.file_path == file && node.name == function)
        .expect("source function");
    let mut calls: Vec<String> = graph
        .all_edges()
        .iter()
        .filter(|edge| edge.source == source.id && edge.kind == EdgeKind::Calls)
        .map(|edge| {
            let target = graph.nodes().iter().find(|node| node.id == edge.target).expect("edge target");
            format!("{}:{}:{}", target.file_path, target.qualified_name, target.start_line)
        })
        .collect();
    calls.sort();
    calls
}

pub(crate) const CASES: &[crate::Case] = &[
    // Fork 4fdda779, __tests__/import-object-member-namesake.test.ts:173.
    ("does_not_answer_an_import_with_a_class_method", || {
        let graph = Graph::index_with_imports(&[
            ("m.ts", "export class C { render() {} }\n"),
            ("walk.ts", "import { render } from './m';\nexport function walk() { return render(); }\n"),
        ]);
        assert_eq!(calls_from(&graph, "walk.ts", "walk"), Vec::<String>::new());
    }),
    // Fork 4fdda779, __tests__/import-object-member-namesake.test.ts:196.
    ("links_an_object_method_called_through_its_object", || {
        let graph = Graph::index_with_imports(&[
            ("m.ts", "export const d = { f() {} };\n"),
            ("walk.ts", "import { d } from './m';\nexport function walk() { return d.f(); }\n"),
        ]);
        assert_eq!(calls_from(&graph, "walk.ts", "walk"), ["m.ts:d::f:1"]);
    }),
];
