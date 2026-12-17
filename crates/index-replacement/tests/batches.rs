use graph_api::{CountReads, FileReads, FileWrites, IndexLayer};
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use index_extract::{FileBundle, FileOutcome};
use index_replacement::{reextract, remove_files};
use index_sync::{SyncResult, SyncRun};
use index_types::IndexOptions;
use shared_model::{Edge, EdgeKind, FileRecord, Language, Node, NodeKind};
use std::{sync::atomic::AtomicBool, time::Instant};

fn empty_sync_result(files: usize) -> SyncResult {
    SyncResult {
        success: false,
        cancelled: false,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: index_data::IndexResult::new(files, 0.0),
        warnings: Vec::new(),
    }
}

fn bundle(path: &str, stamp: i64) -> FileBundle {
    let id = format!("{path}-{stamp}");
    let node = Node {
        id, name: path.into(), qualified_name: path.into(), kind: NodeKind::Function, file_path: path.into(),
        language: Language::Rust, start_line: 1, end_line: 1, start_column: 0, end_column: 1,
        docstring: None, signature: None, visibility: None, is_exported: None, is_async: None,
        is_static: None, is_abstract: None, decorators: None, type_parameters: None, return_type: None,
        updated_at: stamp,
    };
    let row = FileRecord {
        path: path.into(), content_hash: stamp.to_string(), language: Language::Rust, size: 1,
        modified_at: stamp, indexed_at: stamp, node_count: 1, errors: None, generated: None,
    };
    FileBundle {
        path: path.into(), record: Some(row), outcome: FileOutcome::Indexed, nodes: vec![node],
        errors: vec![], text: None, edges: vec![], references: vec![],
    }
}

fn run<'a>(store: &'a MemoryGraph, options: &'a IndexOptions, cancel: Option<&'a AtomicBool>) -> SyncRun<'a, MemoryGraph> {
    SyncRun { root: ".".as_ref(), store, options, indexed_at: 2, cancel, started: Instant::now() }
}

#[test]
fn batch_updates_are_atomic_and_exclude_rewritten_callers() {
    let store = MemoryGraph::default();
    let options = IndexOptions { files_per_batch: 2, threads: 2, ..Default::default() };
    let paths = ["a.rs".to_string(), "b.rs".to_string()];
    let mut a = bundle("a.rs", 1);
    a.edges.push(Edge {
        source: "a.rs-1".into(), target: "b.rs-1".into(), kind: EdgeKind::Calls,
        metadata: None, line: Some(1), column: None, provenance: None,
    });
    let b = bundle("b.rs", 1);
    store.write_batch(&StoreBatch {
        nodes: &[a.nodes.remove(0), b.nodes[0].clone()], files: &[a.record.unwrap(), b.record.unwrap()],
        edges: &a.edges, references: &[],
    }).unwrap();
    assert_eq!(store.counts().unwrap().edges, 1);
    let before = store.revision().unwrap();
    let mut result = empty_sync_result(2);
    let mut progress = |p: &index_data::IndexProgress| {
        let rows = store.all_files().unwrap();
        assert_eq!(rows.len(), 2);
        let stamp = if p.phase == index_data::IndexPhase::Storing { 2 } else { 1 };
        assert!(rows.iter().all(|row| row.indexed_at == stamp));
    };
    let written = reextract(&run(&store, &options, None), &paths, &paths.iter().cloned().collect(),
        &mut result, &mut progress, |path, _| bundle(path, 2), &mut false).unwrap();
    assert_eq!(written, paths);
    assert_eq!(store.revision().unwrap(), before + 1);
    assert_eq!(result.nodes_removed, 2);
    assert_eq!(store.counts().unwrap().edges, 0);
    assert_eq!(result.edges_reattached + result.references_resurrected, 0);
}

#[test]
fn cancelled_file_is_failed() {
    let store = MemoryGraph::default();
    let options = IndexOptions { threads: 1, window: 1, ..Default::default() };
    let cancel = AtomicBool::new(true);
    let mut result = empty_sync_result(2);
    let paths = ["a.rs".into(), "b.rs".into()];
    let written = reextract(&run(&store, &options, Some(&cancel)), &paths, &Default::default(),
        &mut result, &mut |_| {}, |path, token| {
            assert!(token.is_set());
            let mut failed = bundle(path, 2);
            failed.nodes.clear();
            failed.record.as_mut().unwrap().node_count = 0;
            failed.outcome = FileOutcome::Failed;
            failed
        }, &mut false).unwrap();
    assert_eq!(result.failed, ["a.rs"]);
    assert_eq!(written, ["a.rs"]);
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().node_count, 0);
}

#[test]
fn removal_obeys_cancellation() {
    let store = MemoryGraph::default();
    let options = IndexOptions::default();
    let mut result = empty_sync_result(1);
    let file = bundle("a.rs", 1);
    store.write_batch(&StoreBatch { nodes: &file.nodes, files: file.record.as_slice(), ..Default::default() }).unwrap();
    for (cancel, paths, left) in [(false, vec![], 1), (true, vec!["a.rs".into()], 1), (false, vec!["a.rs".into()], 0)] {
        let flag = AtomicBool::new(cancel);
        remove_files(&run(&store, &options, Some(&flag)), paths, &Default::default(), &mut result, &mut false).unwrap();
        assert_eq!(store.all_files().unwrap().len(), left);
    }
    assert_eq!(result.removed, ["a.rs"]);
    assert_eq!(result.nodes_removed, 1);
}
