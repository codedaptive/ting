// codechi:test rit
//! The read-error write gate of store synthesis (fork 4fdda779:5471-5719). Synthesis and duplicate counts over a
//! real store are repo integration tests in crates/tessera/tests/resolve/synthesize_store.rs.

use super::synthesize_store::synthesize_with;
use super::{synth_passes, synthesize_callback_edges, StoreSynthesisGraph};
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::{node, TempStore};
use ::shared::{Edge, EdgeKind, FileRecord, Language, Node, NodeKind};
use ::store::{StoreBatch, StoreError};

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
    let temp = TempStore::new("synthesize-store");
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
                test_level: None,
                generated: None,
                reads_env: None,
            }],
            ..StoreBatch::default()
        })
        .unwrap();
    temp
}

#[test]
#[ignore = "wider than a unit test: opens a real store on disk"]
fn rit_a_graph_read_error_prevents_an_otherwise_nonempty_write() {
    let temp = project();
    let graph = StoreSynthesisGraph::new(&temp.store);
    let ctx = StoreContext::new(&temp.store, temp.root());
    assert_eq!(synthesize_callback_edges(&graph, &ctx, synth_passes()).len(), 1);
    assert!(graph
        .keep::<Option<Node>>(Err(StoreError::InvalidPath {
            path: "graph".into()
        }))
        .is_none());
    assert!(
        matches!(synthesize_with(&temp.store, &graph, &ctx), Err(StoreError::InvalidPath { path }) if path == std::path::PathBuf::from("graph"))
    );
    assert!(temp
        .store
        .edges_out("bm", &[EdgeKind::Calls])
        .unwrap()
        .is_empty());
    assert!(ctx.take_error().is_none());
    assert_eq!(synthesize_with(&temp.store, &graph, &ctx).unwrap(), 1);
}

#[test]
#[ignore = "wider than a unit test: opens a real store on disk"]
fn rit_a_graph_error_wins_over_a_context_error_and_neither_writes_edges() {
    let temp = project();
    let graph = StoreSynthesisGraph::new(&temp.store);
    let ctx = StoreContext::new(&temp.store, temp.root());
    assert_eq!(synthesize_callback_edges(&graph, &ctx, synth_passes()).len(), 1);
    assert!(graph.keep::<Option<Node>>(Err(StoreError::ReadOnly)).is_none());
    assert!(ctx
        .keep::<Option<Node>>(Err(StoreError::InvalidPath {
            path: "context".into()
        }))
        .is_none());
    assert!(matches!(
        synthesize_with(&temp.store, &graph, &ctx),
        Err(StoreError::ReadOnly)
    ));
    assert!(temp
        .store
        .edges_out("bm", &[EdgeKind::Calls])
        .unwrap()
        .is_empty());
    assert!(graph.take_error().is_none());
    assert!(
        matches!(ctx.take_error(), Some(StoreError::InvalidPath { path }) if path == std::path::PathBuf::from("context"))
    );
}
