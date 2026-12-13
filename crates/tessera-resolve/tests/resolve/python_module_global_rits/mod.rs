//! Python external writes to module globals, indexed against fork 4fdda779.

use ::shared_model::{EdgeKind, NodeKind};

use crate::support::e2e::Graph;

fn fixture(extra: Option<(&str, &str)>) -> Graph {
    let mut files = vec![
        ("pkg/__init__.py", ""),
        ("pkg/settings.py", "conn = None\n\n\ndef go():\n    return conn.query()\n"),
        ("pkg/db.py", "class Database:\n    def query(self):\n        pass\n"),
        ("pkg/other.py", "class Other:\n    def query(self):\n        pass\n"),
        ("pkg/setup.py", "from pkg import settings\nfrom pkg.db import Database\n\n\ndef init():\n    settings.conn = Database()\n"),
    ];
    if let Some(file) = extra {
        files.push(file);
    }
    Graph::index_with_imports(&files)
}

fn go_calls(graph: &Graph) -> Vec<(NodeKind, String, String, u32, Option<f64>, Option<String>)> {
    graph.all_edges().iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.line == Some(5))
        .filter(|edge| graph.nodes().iter().any(|n| n.id == edge.source && n.file_path == "pkg/settings.py" && n.name == "go"))
        .map(|edge| {
            let target = graph.nodes().iter().find(|n| n.id == edge.target).expect("edge target");
            let meta = edge.metadata.as_ref();
            (target.kind, target.file_path.clone(), target.qualified_name.clone(), target.start_line,
             meta.and_then(|m| m.get("confidence")?.as_f64()),
             meta.and_then(|m| Some(m.get("resolvedBy")?.as_str()?.to_string())))
        })
        .collect()
}

fn typed_call() -> [(NodeKind, String, String, u32, Option<f64>, Option<String>); 1] {
    [(NodeKind::Method, "pkg/db.py".into(), "Database::query".into(), 2, Some(0.9), Some("instance-method".into()))]
}

pub(crate) const CASES: &[crate::Case] = &[
    // Fork name-matcher.ts:1173-1212,1266-1302: a constructor through an imported module supplies the global's type.
    ("rit_gap2_external_constructor_types_global", || {
        assert_eq!(go_calls(&fixture(None)), typed_call());
    }),
    // Fork name-matcher.ts:1271-1278: an unrelated production module's same-named write is skipped.
    ("rit_gap2_unrelated_module_write_is_skipped", || {
        let graph = fixture(Some(("pkg/noise.py", "import pkg.other as o\n\n\ndef alter():\n    o.conn = 5\n")));
        assert_eq!(go_calls(&graph), typed_call());
    }),
    // Fork name-matcher.ts:1295-1301: assigning None contributes no type and does not invalidate the constructor.
    ("rit_gap2_none_write_preserves_constructor_type", || {
        let graph = fixture(Some(("pkg/clear.py", "from pkg import settings\n\n\ndef clear():\n    settings.conn = None\n")));
        assert_eq!(go_calls(&graph), typed_call());
    }),
    // Fork name-matcher.ts:1295-1301: a non-constructor production write makes the type unknown.
    ("rit_gap2_unknown_write_suppresses_typed_edge", || {
        let graph = fixture(Some(("pkg/breaker.py", "from pkg import settings\n\n\ndef alter():\n    settings.conn = 5\n")));
        assert_eq!(go_calls(&graph), []);
        // Control: without that write the same graph has a typed edge, not a guessed decoy.
        assert_eq!(go_calls(&fixture(None)), typed_call());
    }),
];
