//! Python module-member edges from fork 4fdda779's resolvePythonModuleMember.

use ::shared_model::{EdgeKind, NodeKind};
use crate::support::e2e::Graph;

fn calls_at(graph: &Graph, file: &str, source: &str, line: u32) -> Vec<(EdgeKind, NodeKind, String, String, u32, Option<f64>, Option<String>)> {
    graph.all_edges().iter()
        .filter(|edge| matches!(edge.kind, EdgeKind::Calls | EdgeKind::Instantiates) && edge.line == Some(line))
        .filter(|edge| graph.nodes().iter().any(|n| n.id == edge.source && n.file_path == file && n.name == source))
        .map(|edge| {
            let target = graph.nodes().iter().find(|n| n.id == edge.target).expect("edge target");
            let meta = edge.metadata.as_ref();
            (edge.kind, target.kind, target.file_path.clone(), target.qualified_name.clone(), target.start_line,
             meta.and_then(|m| m.get("confidence")?.as_f64()),
             meta.and_then(|m| Some(m.get("resolvedBy")?.as_str()?.to_string())))
        })
        .collect()
}

pub(crate) const CASES: &[crate::Case] = &[
    // Fork import-resolver.ts:3649-3680, 3698-3803; fixture indexed with fork 4fdda779.
    ("rit_stage3_module_member_and_shadowed_parameter", || {
        let graph = Graph::index_with_imports(&[
            ("pkg/__init__.py", ""),
            ("pkg/ledger.py", "def append(x):\n    return x\n"),
            ("pkg/other.py", "def append(x):\n    return x\n"),
            ("pkg/main.py", "from pkg import ledger\n\n\ndef run():\n    ledger.append(1)\n\n\ndef shadow(ledger):\n    ledger.append(2)\n"),
        ]);
        assert_eq!(calls_at(&graph, "pkg/main.py", "run", 5), [(EdgeKind::Calls, NodeKind::Function, "pkg/ledger.py".into(), "append".into(), 1, Some(0.85), Some("import".into()))]);
        assert_eq!(calls_at(&graph, "pkg/main.py", "shadow", 9), []);
    }),
    // Fork import-resolver.ts:3703-3720; fork fixture stage3-local-alias.
    ("rit_stage3_local_alias_dotted_call_instantiates_class", || {
        let graph = Graph::index_with_imports(&[
            ("pkg/__init__.py", ""),
            ("pkg/ledger.py", "class Klass:\n    def run(self): pass\n\nclass Other:\n    def run(self): pass\n"),
            ("pkg/main.py", "def run():\n    import pkg.ledger as lg\n    lg.Klass.run()\n"),
        ]);
        assert_eq!(calls_at(&graph, "pkg/main.py", "run", 3), [
            (EdgeKind::Instantiates, NodeKind::Class, "pkg/ledger.py".into(), "Klass".into(), 1, Some(0.85), Some("import".into()))
        ]);
    }),
    // Fork import-resolver.ts:3683-3693, 3731-3743, 3797-3800; fork fixture stage3-bare-module.
    ("rit_stage3_bare_import_module_function", || {
        let graph = Graph::index_with_imports(&[
            ("main.py", "import mod\n\n\ndef run():\n    mod.func()\n"),
            ("mod.py", "def func(): pass\n"),
            ("other.py", "def func(): pass\n"),
        ]);
        assert_eq!(calls_at(&graph, "main.py", "run", 5), [
            (EdgeKind::Calls, NodeKind::Function, "mod.py".into(), "func".into(), 1, Some(0.85), Some("import".into()))
        ]);
    }),
];
