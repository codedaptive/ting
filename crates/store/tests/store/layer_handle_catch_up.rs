// codechi:test zit
use std::collections::BTreeSet;

use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord};
use store::layer_file::{EdgeOverride, HeldPath, LayerBelow, LayerFileReads, LayerFileWrites, NodePair, OverrideCause, ReferenceOverride};
use store::location::graph_file_path;
use store::{EdgeKey, FileWrites, LayerSearchTotals, LayeredStore, ReferenceKey, SearchTotals, Store, StoreBatch, StoreError};

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

#[test]
fn layer_handle_forwards_catch_up_writes_and_reads() {
    let dir = TempDir::new("layer-handle-catch-up");
    let base = Store::open_writer(&dir.index()).unwrap();
    let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    let below = LayerBelow {
        depth: 1,
        identity: "base-id".into(),
        commit: "base-commit".into(),
        scope_digest: "base-scope".into(),
    };
    let held = HeldPath { path: "a.rs".into(), blob_id: Some("blob-a".into()) };

    LayerFileWrites::replace_layers_below(&handle, &[below.clone()]).unwrap();
    LayerFileWrites::replace_held_paths(&handle, &["a.rs"], &[held.clone()], &[]).unwrap();

    assert_eq!(LayerFileReads::layers_below_nearest_first(&handle).unwrap(), [below]);
    assert_eq!(LayerFileReads::held_paths(&handle).unwrap(), [held]);
}

#[test]
fn recorded_graph_handle_forwards_catch_up_steps() {
    for case in ["drop-edge", "drop-reference", "retarget-override", "retarget-reference", "retarget-own", "drop-own", "drop-causes", "tombstones", "hides", "edge-overrides", "reference-overrides", "pairs", "pairs-of-base", "totals"] {
        let dir = TempDir::new(case);
        let fields = GraphIdentityFields { store_format: 15, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: None, outside_inputs_digest: "outside".into() };
        let path = graph_file_path(&dir.join("state"), &graph_identity(&fields));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let base = Store::open_writer(&dir.index()).unwrap();
        if case == "pairs" || case == "pairs-of-base" {
            base.write_batch(&StoreBatch { nodes: &[node("old", "old", "a.rs", 1)], files: &[file("a.rs", "old")], ..Default::default() }).unwrap();
        }
        let handle = LayeredStore::create(&path, Box::new(base)).unwrap().into_store();
        handle.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
        let old = EdgeKey::from(&call("a", "b", Some(1)));
        let new = EdgeKey::from(&call("a", "c", Some(1)));
        let reference = ReferenceKey::from(&reference("a", "run", "a.rs"));
        let cause = OverrideCause::Name("run".into());
        let entry = EdgeOverride { hidden: old.clone(), causes: BTreeSet::from([cause.clone()]) };
        let ref_entry = ReferenceOverride { hidden: reference.clone(), causes: BTreeSet::from([cause.clone()]) };
        match case {
            "drop-edge" => {
                handle.replace_edge_overrides(&[entry]).unwrap();
                assert_eq!(handle.drop_edge_overrides(&[old]).unwrap(), 1);
                assert!(handle.edge_overrides().unwrap().is_empty());
            }
            "drop-reference" => {
                handle.replace_reference_overrides(&[ref_entry]).unwrap();
                assert_eq!(handle.drop_reference_overrides(&[reference]).unwrap(), 1);
                assert!(handle.reference_overrides().unwrap().is_empty());
            }
            "retarget-override" => {
                handle.replace_edge_overrides(&[entry]).unwrap();
                assert_eq!(handle.retarget_edge_overrides(&[(old, new.clone())]).unwrap(), 1);
                assert_eq!(handle.edge_overrides().unwrap(), [EdgeOverride { hidden: new, causes: BTreeSet::from([cause]) }]);
            }
            "retarget-reference" => {
                let other_reference = ReferenceKey::from(&crate::rows::reference("a", "other", "a.rs"));
                handle.replace_reference_overrides(&[ref_entry]).unwrap();
                assert_eq!(handle.retarget_reference_overrides(&[(reference, other_reference.clone())]).unwrap(), 1);
                assert_eq!(handle.reference_overrides().unwrap(), [ReferenceOverride { hidden: other_reference, causes: BTreeSet::from([cause]) }]);
            }
            "retarget-own" | "drop-own" => {
                handle.write_batch(&StoreBatch { nodes: &[node("a", "a", "a.rs", 1), node("b", "b", "a.rs", 5), node("c", "c", "a.rs", 9)], edges: &[call("a", "b", Some(1))], ..Default::default() }).unwrap();
                if case == "retarget-own" {
                    assert_eq!(handle.retarget_own_edges(&[(old, new)]).unwrap(), 1);
                    assert_eq!(handle.edges_into(&["c"], &[]).unwrap(), [call("a", "c", Some(1))]);
                } else {
                    assert_eq!(handle.drop_own_edges(&[old]).unwrap(), 1);
                    assert!(handle.edges_into(&["b"], &[]).unwrap().is_empty());
                }
            }
            "drop-causes" => {
                handle.replace_edge_overrides(&[entry]).unwrap();
                assert_eq!(handle.drop_override_causes(&[cause]).unwrap(), 1);
                assert!(handle.edge_overrides().unwrap().is_empty());
            }
            "tombstones" => {
                handle.replace_held_paths(&["gone.rs"], &[], &["gone.rs"]).unwrap();
                assert_eq!(handle.tombstones().unwrap(), ["gone.rs"]);
            }
            "hides" => {
                handle.replace_edge_overrides(&[entry]).unwrap();
                assert_eq!(handle.hides().unwrap().hidden_edges, [old]);
            }
            "edge-overrides" => {
                handle.replace_edge_overrides(&[entry.clone()]).unwrap();
                assert_eq!(handle.edge_overrides().unwrap(), [entry]);
            }
            "reference-overrides" => {
                handle.replace_reference_overrides(&[ref_entry.clone()]).unwrap();
                assert_eq!(handle.reference_overrides().unwrap(), [ref_entry]);
            }
            "pairs" | "pairs-of-base" => {
                FileWrites::replace_file_rows(&handle, &["a.rs"], &StoreBatch { nodes: &[node("new", "new", "a.rs", 1)], files: &[file("a.rs", "new")], ..Default::default() }).unwrap();
                let pair = NodePair { layer_node_id: "new".into(), base_node_id: "old".into() };
                handle.replace_node_pairs("a.rs", &[pair.clone()]).unwrap();
                if case == "pairs" {
                    assert_eq!(handle.pairs_of_layer_nodes(&["new"]).unwrap(), [pair]);
                } else {
                    assert_eq!(handle.pairs_of_base_nodes(&["old"]).unwrap(), [pair]);
                }
            }
            "totals" => {
                let totals = LayerSearchTotals { own: SearchTotals { documents: 3, tokens: 13 }, hidden: SearchTotals { documents: 1, tokens: 7 } };
                handle.write_search_totals(&totals).unwrap();
                assert_eq!(LayerFileReads::search_totals(&handle).unwrap(), Some(totals));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn layer_handle_retargets_paired_node_callers() {
    let dir = TempDir::new("layer-handle-node-pairs");
    let base = Store::open_writer(&dir.index()).unwrap();
    base.write_batch(&StoreBatch {
        nodes: &[node("old", "old", "a.rs", 1), node("b", "b", "b.rs", 1)],
        edges: &[call("b", "old", Some(1))],
        files: &[file("a.rs", "old"), file("b.rs", "b")],
        ..Default::default()
    }).unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    FileWrites::replace_file_rows(
        &layer,
        &["a.rs"],
        &StoreBatch { nodes: &[node("new", "new", "a.rs", 1)], files: &[file("a.rs", "new")], ..Default::default() },
    ).unwrap();
    let handle = layer.into_store();

    assert_eq!(
        LayerFileWrites::replace_node_pairs(&handle, "a.rs", &[NodePair { layer_node_id: "new".into(), base_node_id: "old".into() }]).unwrap(),
        1,
    );
    let expected = [call("b", "new", Some(1))];
    assert_eq!(handle.edges_into(&["new"], &[]).unwrap(), expected);
    assert_eq!(handle.edges_in("new", &[]).unwrap(), expected);
}

#[test]
fn plain_store_rejects_layer_file_catch_up_calls() {
    let dir = TempDir::new("plain-store-layer-file");
    let handle = Store::open_writer(&dir.index()).unwrap();
    let path = dir.index();

    assert!(matches!(
        LayerFileWrites::replace_layers_below(&handle, &[]),
        Err(StoreError::NotAnOverlay { path: found }) if found == path
    ));
    assert!(matches!(
        LayerFileReads::held_paths(&handle),
        Err(StoreError::NotAnOverlay { path: found }) if found == path
    ));
}
