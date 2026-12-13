//! Imported Python bases and inherited members, from fork 4fdda779.

use ::shared_model::{EdgeKind, NodeKind};
use crate::support::e2e::Graph;

fn fixture(child: &str) -> Graph {
    Graph::index_with_imports(&[
        ("pkg/__init__.py", ""),
        ("pkg/base.py", "class Base:\n    def helper(self):\n        return 1\n"),
        ("pkg/child.py", child),
        ("pkg/other.py", "class Other:\n    def helper(self):\n        return 2\n"),
    ])
}

fn targets(graph: &Graph, source: &str, kind: EdgeKind, line: u32) -> Vec<(NodeKind, String, String, u32)> {
    graph.all_edges().iter()
        .filter(|edge| edge.kind == kind && edge.line == Some(line))
        .filter(|edge| graph.nodes().iter().any(|n| n.id == edge.source && n.file_path == "pkg/child.py" && n.name == source))
        .map(|edge| {
            let node = graph.nodes().iter().find(|n| n.id == edge.target).expect("edge target");
            (node.kind, node.file_path.clone(), node.qualified_name.clone(), node.start_line)
        })
        .collect()
}

const CHILD: &str = "from pkg.base import Base\n\n\nclass Child(Base):\n    def run(self):\n        return self.helper\n\n    def call(self):\n        return self.helper()\n";
const SHADOW: &str = "from pkg.base import Base\n\nclass Base:\n    def helper(self):\n        return 2\n\nclass Child(Base):\n    def run(self):\n        return self.helper\n\n    def call(self):\n        return self.helper()\n";

pub(crate) const CASES: &[crate::Case] = &[
    // name-matcher.ts:295-305, 349-354, 486-510: a self member value walks the imported base.
    ("rit_gap1_imported_base_member_reference", || {
        let graph = fixture(CHILD);
        assert_eq!(targets(&graph, "run", EdgeKind::References, 6), [(NodeKind::Method, "pkg/base.py".into(), "Base::helper".into(), 2)]);
        assert_eq!(targets(&graph, "Child", EdgeKind::Extends, 4), [(NodeKind::Class, "pkg/base.py".into(), "Base".into(), 1)]);
    }),
    ("rit_gap1_imported_base_member_call", || {
        let graph = fixture(CHILD);
        assert_eq!(targets(&graph, "call", EdgeKind::Calls, 9), [(NodeKind::Method, "pkg/base.py".into(), "Base::helper".into(), 2)]);
    }),
    // name-matcher.ts:395-410: an import binding takes precedence over a same-named local class.
    ("rit_gap1_import_beats_local_class_for_member_reference", || {
        let graph = fixture(SHADOW);
        assert_eq!(targets(&graph, "run", EdgeKind::References, 9), [(NodeKind::Method, "pkg/base.py".into(), "Base::helper".into(), 2)]);
        assert_eq!(targets(&graph, "Child", EdgeKind::Extends, 7), [(NodeKind::Class, "pkg/base.py".into(), "Base".into(), 1)]);
    }),
    ("rit_gap1_import_beats_local_class_for_member_call", || {
        let graph = fixture(SHADOW);
        assert_eq!(targets(&graph, "call", EdgeKind::Calls, 12), [(NodeKind::Method, "pkg/base.py".into(), "Base::helper".into(), 2)]);
    }),
];
