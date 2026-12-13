use index_build::engine_test_support::{built, put};
use index_replacement::reextract;
use index_sync::{SyncResult, SyncRun};
use index_types::{new_index_result, IndexOptions};
use index_data::IndexProgress;
use std::{collections::HashSet, sync::atomic::AtomicBool, time::Instant};
use store::Store;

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
        extraction: new_index_result(files, 0.0),
        warnings: Vec::new(),
    }
}

#[test]
fn a_batch_of_files_calling_each_other_is_never_seen_absent_and_keeps_no_edge_from_a_gone_node() {
    let (a, b) = ("pub fn a() {\n    b();\n}\n", "pub fn b() {\n    a();\n}\n");
    let (root, store) = built("reextract-pair", &[("a.rs", a), ("b.rs", b)]);
    assert!(store.counts().unwrap().edges > 0, "the cold build stored edges");
    let reader = Store::open_reader(&root.parent().unwrap().join("index.db")).unwrap();
    put(&root, "a.rs", &format!("// moved\n{a}"));
    put(&root, "b.rs", &format!("// moved\n{b}"));
    let options = IndexOptions { files_per_batch: 2, threads: 2, ..IndexOptions::default() };
    let run =
        SyncRun { root: &root, store: &store, options: &options, indexed_at: 5, cancel: None, started: Instant::now() };
    let paths = ["a.rs".to_string(), "b.rs".to_string()];
    let rewritten: HashSet<String> = paths.iter().cloned().collect();
    let mut result = empty_sync_result(2);
    let mut absent = Vec::new();
    let mut look = |p: &IndexProgress| {
        let seen = reader.file_hashes().unwrap();
        let missing = paths.iter().filter(|path| !seen.iter().any(|(s, _)| s == *path));
        absent.extend(missing.map(|path| (p.phase, p.current, path.clone())));
    };
    reextract(&run, &paths, &rewritten, &mut result, &mut look, &[], &mut false).unwrap();
    assert!(absent.is_empty(), "a reader saw a file absent mid-replace: {absent:?}");
    let ids: Vec<String> = paths.iter().flat_map(|p| store.nodes_by_file(p).unwrap()).map(|n| n.id).collect();
    let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let known: HashSet<&str> = id_refs.iter().copied().collect();
    let dangling: Vec<_> =
        store.edges_into(&id_refs, &[]).unwrap().into_iter().filter(|e| !known.contains(e.source.as_str())).collect();
    assert!(dangling.is_empty(), "edges from the files' old nodes: {dangling:?}");
    assert_eq!(result.edges_reattached + result.references_resurrected, 0, "both callers are rewritten");
}

#[test]
fn a_flag_set_before_the_run_records_the_handed_over_file_failed_with_kernel_cancelled() {
    let (root, store) = built("reextract-preset-cancel", &[("a.rs", "pub fn a() {}\n")]);
    put(&root, "a.rs", "pub fn a() {}\npub fn a2() {}\n");
    let cancel = AtomicBool::new(true);
    let options = IndexOptions { threads: 1, window: 1, ..IndexOptions::default() };
    let run = SyncRun {
        root: &root,
        store: &store,
        options: &options,
        indexed_at: 5,
        cancel: Some(&cancel),
        started: Instant::now(),
    };
    let paths = ["a.rs".to_string()];
    let rewritten = paths.iter().cloned().collect();
    let mut result = empty_sync_result(1);
    reextract(&run, &paths, &rewritten, &mut result, &mut |_| {}, &[], &mut false).unwrap();
    assert_eq!(result.failed, ["a.rs"]);
    let record = store.file_by_path("a.rs").unwrap().unwrap();
    let codes: Vec<Option<&str>> = record.errors.iter().flatten().map(|e| e.code.as_deref()).collect();
    assert_eq!(codes, [Some("kernel_cancelled")]);
    assert_eq!(record.node_count, 0);
}
