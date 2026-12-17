use crate::fixtures::*;
use graph_data::{IndexCompletion, StoreBatch};
use shared::test_support::TempDir as TestDir;
use shared_model::EdgeKind;
use store_handle::Store;
use store_overlay::LayeredStore;
pub(super) fn base(label: &str) -> (TestDir, Store) {
    let (dir, base) = writer(label);
    let nodes = [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)];
    let edges = [edge("a1", "a2", EdgeKind::Calls, Some(1))];
    let refs = [reference("a1", "missing", "a.ts")];
    base.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, references: &refs, files: &[file("a.ts", "h1")] })
        .unwrap();
    (dir, base)
}

#[test]
fn handle_completion_folds_stack() {
    for (case, incomplete, expected) in [
        ("handle-complete", false, IndexCompletion::Complete),
        ("handle-incomplete", true, IndexCompletion::Incomplete),
    ] {
        let (dir, base) = writer(case);
        if incomplete {
            base.begin_index_job(1).unwrap();
        } else {
            base.set_metadata("write_count", "1", 1).unwrap();
        }
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        handle.set_metadata("write_count", "2", 1).unwrap();
        assert_eq!(handle.completion().unwrap(), expected, "{case}");
    }
}
#[test]
fn handle_writes_land_only_in_overlay() {
    let (dir, base) = base("handle-writes");
    base.set_metadata("key", "base", 1).unwrap();
    base.clear_name_segment_vocab().unwrap();
    let base_path = base.path().to_path_buf();
    let overlay_path = dir.join("overlay.db");
    let handle = LayeredStore::create(&overlay_path, Box::new(base)).unwrap().into_store();
    assert!(handle.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
    let healed = [("alpha".to_string(), "alpha".to_string()), ("beta".to_string(), "beta".to_string())];
    assert_eq!(handle.name_segment_vocab_after(None, 10).unwrap(), healed);
    handle
        .write_batch(&StoreBatch {
            nodes: &[node("b1", "gamma", "b.ts", 1)],
            files: &[file("b.ts", "hb")],
            ..Default::default()
        })
        .unwrap();
    handle
        .replace_file_rows(
            &["b.ts"],
            &StoreBatch {
                nodes: &[node("b2", "delta", "b.ts", 1)],
                files: &[file("b.ts", "hb2")],
                ..Default::default()
            },
        )
        .unwrap();
    handle.delete_file_rows("a.ts").unwrap();
    handle.set_metadata("key", "overlay", 2).unwrap();
    handle.close().unwrap();

    let base = Store::open_reader(&base_path).unwrap();
    assert_eq!(base.all_files().unwrap(), [file("a.ts", "h1")]);
    assert_eq!(base.nodes_by_file("a.ts").unwrap(), [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)]);
    assert_eq!(base.metadata("key").unwrap().as_deref(), Some("base"));
    assert!(base.name_segment_vocab_after(None, 10).unwrap().is_empty());
    drop(base);
    let handle =
        LayeredStore::open(&overlay_path, Box::new(Store::open_writer(&base_path).unwrap())).unwrap().into_store();
    assert_eq!(handle.all_files().unwrap(), [file("b.ts", "hb2")]);
    assert_eq!(handle.nodes_by_file("b.ts").unwrap(), [node("b2", "delta", "b.ts", 1)]);
    assert!(handle.nodes_by_file("a.ts").unwrap().is_empty());
    assert_eq!(handle.metadata("key").unwrap().as_deref(), Some("overlay"));
}

#[test]
fn handle_prune_keeps_names_the_merged_view_carries() {
    let (dir, base) = base("handle-prune");
    base.clear_name_segment_vocab().unwrap();
    let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    assert!(handle.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
    handle
        .write_batch(&StoreBatch {
            nodes: &[node("b1", "gamma", "b.ts", 1)],
            files: &[file("b.ts", "hb")],
            ..Default::default()
        })
        .unwrap();
    handle.delete_file_rows("b.ts").unwrap();
    handle.prune_name_segment_vocab().unwrap();
    let kept = [("alpha".to_string(), "alpha".to_string()), ("beta".to_string(), "beta".to_string())];
    assert_eq!(handle.name_segment_vocab_after(None, 10).unwrap(), kept);
}

#[test]
fn same_hash_stat_row_keeps_base_rows() {
    for (label, hash, replace, expected_ids, expected_edges, expected_nodes) in [
        ("same", "h1", false, vec!["a1", "a2"], 1, 2),
        ("different", "h2", false, vec![], 0, 0),
        ("reshadow", "h1", true, vec!["new"], 0, 1),
    ] {
        let (dir, base) = base(label);
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let mut stat = file("a.ts", hash);
        stat.size = 99;
        stat.modified_at = 100;
        stat.indexed_at = 101;
        handle.write_batch(&StoreBatch { files: &[stat.clone()], ..Default::default() }).unwrap();
        if replace {
            handle
                .replace_file_rows(
                    &["a.ts"],
                    &StoreBatch {
                        nodes: &[node("new", "newname", "a.ts", 1)],
                        files: &[stat.clone()],
                        ..Default::default()
                    },
                )
                .unwrap();
        }
        let ids: Vec<_> = handle.nodes_by_file("a.ts").unwrap().into_iter().map(|n| n.id).collect();
        assert_eq!(ids, expected_ids, "{label}");
        let edges = handle.edges_out("a1", &[]).unwrap();
        assert_eq!(edges.len(), expected_edges, "{label}");
        if label == "same" {
            assert_eq!(edges, [edge("a1", "a2", EdgeKind::Calls, Some(1))]);
        }
        let counts = handle.counts().unwrap();
        assert_eq!((counts.files, counts.nodes, counts.edges), (1, expected_nodes, expected_edges), "{label}");
        assert_eq!(handle.file_by_path("a.ts").unwrap(), Some(stat), "{label}");
    }
}
