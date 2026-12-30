//! Fixtures the pool's tests share: a reference, inboxes on a queue and what they receive, and helpers over a
//! real temporary store, among them the sequential output a pool must match. Test-only.

use super::chunk_queue::ChunkQueue;
use super::pool_message::ToWorker;
use super::worker_inbox::WorkerInbox;
use super::ChunkOut;
use crate::driver::ReferenceResolver;
use ::extract::extract_file;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared::{EdgeKind, FileRecord, Language, ReferenceKind, UnresolvedReference};
use ::store::location::DATABASE_FILENAME;
use ::store::{Store, StoreBatch, StoreError};
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) fn reference(name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(),
        reference_name: name.into(),
        reference_kind: EdgeKind::Calls.into(),
        line: 1,
        column: 1,
        file_path: Some("a.rs".into()),
        language: Some(Language::Rust),
        candidates: None,
        row_id: None,
        ..Default::default()
    }
}

/// Worker `worker`'s inbox on `queue`.
pub(super) fn inbox(queue: &Arc<ChunkQueue>, worker: usize) -> WorkerInbox {
    WorkerInbox {
        queue: Arc::clone(queue),
        worker,
    }
}

/// One chunk of one reference per name.
pub(super) fn chunks(names: &[&str]) -> Vec<Vec<UnresolvedReference>> {
    names.iter().map(|name| vec![reference(name)]).collect()
}

/// `inbox`'s next message in words: `chunk <batch>/<index> <names>`, `forget <ids>`, or `closed`.
pub(super) fn received(inbox: &WorkerInbox) -> String {
    match inbox.recv() {
        Ok(ToWorker::Chunk { batch, index, refs }) => {
            let names: Vec<_> = refs.iter().map(|r| r.reference_name.as_str()).collect();
            format!("chunk {batch}/{index} {}", names.join(","))
        }
        Ok(ToWorker::ForgetSupertypes(ids)) => format!("forget {}", ids.join(",")),
        Err(_) => "closed".into(),
    }
}

pub(crate) fn db(t: &TempStore) -> PathBuf {
    t.root().parent().unwrap().join("index").join(DATABASE_FILENAME)
}

pub(crate) fn reader(db: PathBuf) -> impl Fn() -> Result<Store, StoreError> + Send + Sync + Clone {
    move || Store::open_reader(&db)
}

pub(crate) fn sequential(t: &TempStore, refs: &[UnresolvedReference]) -> ChunkOut {
    let ctx = StoreContext::new(&t.store, t.root());
    let imports = JsImportResolver::new();
    let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
    let result = resolver.resolve_all(refs);
    ChunkOut {
        edges: resolver.create_edges(&result.resolved),
        type_member_edges: {
            let mut edges = resolver.unresolved_type_member_edges(&result.unresolved);
            edges.extend(resolver.type_qualified_call_edges(&result.resolved));
            edges
        },
        resolved: result.resolved,
        unresolved: result.unresolved,
        stats: result.stats,
    }
}

pub(super) fn write_file(t: &TempStore, path: &str, content: &str, language: Language) {
    t.write(path, content);
    let mut found = extract_file(path, content, language).unwrap();
    for r in &mut found.unresolved_references {
        r.file_path = Some(path.into());
        r.language = Some(language);
    }
    let file = FileRecord {
        path: path.into(),
        content_hash: "h".into(),
        language,
        size: content.len() as u64,
        modified_at: 0,
        indexed_at: 0,
        node_count: found.nodes.len() as u32,
        errors: None,
        test_level: None,
        generated: None,
        reads_env: None,
    };
    t.store
        .write_batch(&StoreBatch {
            nodes: &found.nodes,
            edges: &found.edges,
            references: &found.unresolved_references,
            files: &[file],
        })
        .unwrap();
}

pub(super) fn non_prerequisites(t: &TempStore) -> Vec<UnresolvedReference> {
    t.store
        .pending_references_after(0, 1000, None)
        .unwrap()
        .into_iter()
        .filter(|r| {
            !matches!(
                r.reference_kind,
                ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)
            )
        })
        .collect()
}
