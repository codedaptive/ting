//! Failed synthesis keeps the pending flag and publishes no partial result.

use resolve_synthesis::{refresh_synthesis, synthesis_due};
use resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::{node, TempStore};
use ::shared::{Edge, EdgeKind, FileRecord, Language, NodeKind};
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
    ctx.keep::<()>(Err(StoreError::ReadOnly));
    ctx.keep::<()>(Err(StoreError::InvalidPath { path: "later".into() }));
    assert!(matches!(refresh_synthesis(&t.store, &ctx, 2), Err(StoreError::ReadOnly)));
    assert!(synthesis_due(&t.store).unwrap());
    assert!(t.store.edges_out("bm", &[EdgeKind::Calls]).unwrap().is_empty());
    assert_eq!(refresh_synthesis(&t.store, &ctx, 3).unwrap(), Some(1));
    assert_eq!(t.store.edges_out("bm", &[EdgeKind::Calls]).unwrap().len(), 1);
    assert!(!synthesis_due(&t.store).unwrap());
    assert_eq!(refresh_synthesis(&t.store, &ctx, 4).unwrap(), None);
}
