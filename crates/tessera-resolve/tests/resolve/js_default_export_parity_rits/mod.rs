//! CommonJS forwarding and export-clause bindings, following import-resolver.ts:377-395 and
//! 4316-4345 at fork 4fdda779.

use ::shared_model::{EdgeKind, NodeKind};

use crate::support::e2e::Graph;

// Return actual call edges from go at a line, retaining target kind, qualification and location.
fn go_calls_at(graph: &Graph, file: &str, line: u32) -> Vec<(NodeKind, String, String, u32)> {
    graph.all_edges().iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.line == Some(line))
        .filter(|edge| graph.nodes().iter().any(|n| n.id == edge.source && n.file_path == file && n.name == "go"))
        .map(|edge| {
            let target = graph.nodes().iter().find(|n| n.id == edge.target).expect("edge target");
            (target.kind, target.file_path.clone(), target.qualified_name.clone(), target.start_line)
        })
        .collect()
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_gap4_fork_fixture_call_edges", || {
        let graph = Graph::index_with_imports(&[
            ("fwd.js", "exports.guess = function guess() {};\nmodule.exports = require(\"./missing\");\n"),
            ("lib.js", "exports.helper = function helper() {};\nfunction main() {}\nmodule.exports = main;\n"),
            ("nsfwd.js", "module.exports = require(\"./real\");\n"),
            ("real.js", "function foo() {}\nmodule.exports = { foo };\n"),
            ("use.mjs", "import main from \"./lib.js\";\nimport fwd from \"./fwd.js\";\nimport * as ns from \"./nsfwd.js\";\n\nexport function go() {\n  main();\n  fwd();\n  ns.foo();\n}\n"),
        ]);
        assert_eq!(go_calls_at(&graph, "use.mjs", 6), [(NodeKind::Function, "lib.js".into(), "main".into(), 2)]);
        assert_eq!(go_calls_at(&graph, "use.mjs", 7), []);
        assert_eq!(go_calls_at(&graph, "use.mjs", 8), [(NodeKind::Function, "real.js".into(), "foo".into(), 1)]);
    }),
    ("rit_gap5_fork_fixture_call_edge", || {
        let graph = Graph::index_with_imports(&[
            ("lib.js", "class Box {\n  impl() {}\n}\nfunction impl() {}\nexport { impl as alias, Box };\n"),
            ("use.js", "import { alias } from \"./lib.js\";\n\nexport function go() {\n  alias();\n}\n"),
        ]);
        assert_eq!(go_calls_at(&graph, "use.js", 4), [(NodeKind::Function, "lib.js".into(), "impl".into(), 4)]);
    }),
];
