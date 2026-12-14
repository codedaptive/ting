//! Store synthesis and duplicate counts over a real store (fork 4fdda779:5471-5719). `edge` and `project` are
//! copied from crates/resolve/src/synthesis/synthesize_store_tests.rs, as the two read-error tests there (they need
//! crate-only items) use them too.

use ::resolve_synthesis::{synth_passes, synthesize_callback_edges, synthesize_store};
use ::resolve_synthesis_graph::StoreSynthesisGraph;
use ::resolve_base_store::StoreContext;
use ::resolve_base_model::test_support::node;
use crate::support::TempStore;
use ::shared_model::{Edge, EdgeKind, FileRecord, Language, NodeKind};
use graph_api::GraphError;
use ::store::StoreBatch;

fn edge(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

fn project() -> TempStore {
    let temp = crate::support::temp_store("synthesize-store");
    temp.store
        .write_batch(&StoreBatch {
            nodes: &[
                node(
                    "base",
                    NodeKind::Interface,
                    "Source",
                    "Source",
                    "lib.rs",
                    Language::Rust,
                    1,
                ),
                node(
                    "bm",
                    NodeKind::Method,
                    "read",
                    "Source.read",
                    "lib.rs",
                    Language::Rust,
                    2,
                ),
                node(
                    "concrete",
                    NodeKind::Struct,
                    "File",
                    "File",
                    "lib.rs",
                    Language::Rust,
                    4,
                ),
                node(
                    "cm",
                    NodeKind::Method,
                    "read",
                    "File.read",
                    "lib.rs",
                    Language::Rust,
                    6,
                ),
            ],
            edges: &[
                edge("base", "bm", EdgeKind::Contains),
                edge("concrete", "base", EdgeKind::Implements),
                edge("concrete", "cm", EdgeKind::Contains),
            ],
            files: &[FileRecord {
                path: "lib.rs".into(),
                content_hash: "hash".into(),
                language: Language::Rust,
                size: 0,
                modified_at: 0,
                indexed_at: 0,
                node_count: 4,
                errors: None,
                generated: None,
            }],
            ..StoreBatch::default()
        })
        .unwrap();
    temp
}

#[test]
fn rit_a_context_read_error_prevents_an_otherwise_nonempty_write() {
    let temp = project();
    let ctx = StoreContext::new(&temp.store, temp.root());
    assert!(ctx
        .errors.keep::<Option<String>>(Err(GraphError::Backend("first".into())))
        .is_none());
    assert!(ctx
        .errors.keep::<Option<String>>(Err(GraphError::ReadOnly))
        .is_none());
    assert!(
        matches!(synthesize_store(&temp.store, &ctx), Err(GraphError::Backend(path)) if path == "first")
    );
    assert!(temp
        .store
        .edges_out("bm", &[EdgeKind::Calls])
        .unwrap()
        .is_empty());
    assert!(ctx.errors.take().is_none());
    assert_eq!(synthesize_store(&temp.store, &ctx).unwrap(), 1);
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_an_empty_store_synthesizes_zero_edges", || {
        let temp = crate::support::temp_store("synthesize-store-empty");
        assert_eq!(
            synthesize_store(&temp.store, &StoreContext::new(&temp.store, temp.root())).unwrap(),
            0
        );
    }),
    ("rit_store_entry_writes_the_registry_output_and_counts_store_ignored_duplicates", || {
        let temp = project();
        let ctx = StoreContext::new(&temp.store, temp.root());
        let expected =
            synthesize_callback_edges(&StoreSynthesisGraph::new(&temp.store), &ctx, synth_passes());
        assert_eq!(expected.len(), 1);
        assert_eq!(
            (&expected[0].source[..], &expected[0].target[..]),
            ("bm", "cm")
        );
        assert!(temp
            .store
            .edges_out("bm", &[EdgeKind::Calls])
            .unwrap()
            .is_empty());
        assert_eq!(synthesize_store(&temp.store, &ctx).unwrap(), 1);
        assert_eq!(
            temp.store.edges_out("bm", &[EdgeKind::Calls]).unwrap(),
            expected
        );
        assert_eq!(synthesize_store(&temp.store, &ctx).unwrap(), 1);
        assert_eq!(
            temp.store.edges_out("bm", &[EdgeKind::Calls]).unwrap(),
            expected
        );
    }),
];
