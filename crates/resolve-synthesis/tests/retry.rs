//! Failed synthesis keeps the pending flag and publishes no partial result.

use graph_memory::MemoryGraph;
use resolve_test_project::TempProject;
use graph_api::FileWrites;
use resolve_synthesis::{refresh_synthesis, synthesis_due};
use resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::resolve_base_store::StoreContext;
use shared_model::fixtures::node;
use ::shared_model::{Edge, EdgeKind, FileRecord, Language, NodeKind};
use graph_api::{EdgeReads, MetadataWrites};
use graph_data::{GraphError, StoreBatch};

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

fn project() -> TempProject<MemoryGraph> {
    let temp = TempProject::new("synthesize-store", |_| MemoryGraph::default());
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
fn a_read_failure_leaves_synthesis_pending_until_a_successful_retry() {
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    t.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", 1).unwrap();
    ctx.errors.keep::<()>(Err(GraphError::ReadOnly));
    ctx.errors.keep::<()>(Err(GraphError::Backend("later".into())));
    assert!(matches!(refresh_synthesis(&t.store, &ctx, 2), Err(GraphError::ReadOnly)));
    assert!(synthesis_due(&t.store).unwrap());
    assert!(t.store.edges_out("bm", &[EdgeKind::Calls]).unwrap().is_empty());
    assert_eq!(refresh_synthesis(&t.store, &ctx, 3).unwrap(), Some(1));
    assert_eq!(t.store.edges_out("bm", &[EdgeKind::Calls]).unwrap().len(), 1);
    assert!(!synthesis_due(&t.store).unwrap());
    assert_eq!(refresh_synthesis(&t.store, &ctx, 4).unwrap(), None);
}

#[test]
fn gates_and_replacement_follow_the_live_graph() {
    use resolve_synthesis::{file_opens_synthesis, synthesize_store, write_synthesized_edges};
    let t = project();
    let ctx = StoreContext::new(&t.store, t.root());
    assert!(!synthesis_due(&t.store).unwrap());
    assert!(!file_opens_synthesis(&t.store, "lib.rs", None).unwrap());
    assert!(file_opens_synthesis(&t.store, "lib.rs", Some("trait A {}")).unwrap());
    assert_eq!(synthesize_store(&t.store, &ctx).unwrap(), 1);
    let e = t.store.edges_out("bm", &[EdgeKind::Calls]).unwrap().remove(0);
    assert!(file_opens_synthesis(&t.store, "lib.rs", None).unwrap());
    assert_eq!(write_synthesized_edges(&t.store, &[e.clone(), e], &[]).unwrap(), 2);
    assert_eq!(t.store.edges_out("bm", &[]).unwrap().len(), 1);
    assert_eq!(write_synthesized_edges(&t.store, &[], &["lib.rs"]).unwrap(), 0);
    assert!(file_opens_synthesis(&t.store, "lib.rs", None).unwrap());
    assert!(!file_opens_synthesis(&t.store, "missing", None).unwrap());
    t.store.write_batch(&StoreBatch {
        references: &[shared_model::UnresolvedReference { from_node_id: "bm".into(), ..Default::default() }],
        ..Default::default()
    }).unwrap();
    assert!(synthesis_due(&t.store).unwrap());
}
