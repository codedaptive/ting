// codechi:test zit
use std::collections::BTreeSet;

use shared::Language;
use store::layer_file::{EdgeOverride, LayerFileReads, OverrideCause, ReferenceOverride};
use store::{EdgeKey, HideCauses, LayeredStore, ReferenceKey, Store, StoreBatch, StoreError};

use crate::rows::{call, file, node, reference};
use crate::temp_dir::TempDir;

#[test]
fn hide_writes_record_the_callers_causes() {
    for operation in [
        "delete_edges_by_key", "delete_edges_by_id", "replace_edges_by_key_with_references",
        "replace_edges_with_references", "park_references_by_key", "delete_references_by_key",
        "park_references", "delete_references_by_row_id", "persist_resolve_batch",
        "requeue_names", "requeue_language", "requeue_retryable", "requeue_files",
    ] {
        let dir = TempDir::new("write-hide-causes");
        let base = Store::open_writer(&dir.index()).unwrap();
        let edge = call("a", "b", Some(3));
        let reference = reference("a", "pkg.tail", "a.rs");
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "a", "a.rs", 1), node("b", "b", "b.rs", 1)],
            files: &[file("a.rs", "a"), file("b.rs", "b")],
            edges: std::slice::from_ref(&edge),
            references: std::slice::from_ref(&reference),
        }).unwrap();
        if operation.starts_with("requeue_") {
            base.park_references_by_key(&[ReferenceKey::from(&reference)], &HideCauses::new()).unwrap();
        }
        base.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
        let store = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let edge_key = EdgeKey::from(&edge);
        let reference_key = ReferenceKey::from(&reference);
        let passed = BTreeSet::from([
            OverrideCause::Name("chosen".into()),
            OverrideCause::ModuleConfigurationFile("Cargo.toml".into()),
        ]);
        let edge_causes = HideCauses::from([(edge_key.clone(), passed.clone())]);
        let reference_causes = HideCauses::from([(reference_key.clone(), passed.clone())]);
        let is_edge = operation.contains("edges");
        if is_edge {
            let id = store.resolution_edges_by_source_files(&["a.rs".into()]).unwrap()[0].edge_id;
            let id_causes = HideCauses::from([(id, passed.clone())]);
            match operation {
                "delete_edges_by_key" => { store.delete_edges_by_key(&[edge_key.clone()], &edge_causes).unwrap(); }
                "delete_edges_by_id" => { store.delete_edges_by_id(&[id], &id_causes).unwrap(); }
                "replace_edges_by_key_with_references" => { store.replace_edges_by_key_with_references(&[edge_key.clone()], &[], &edge_causes).unwrap(); }
                "replace_edges_with_references" => { store.replace_edges_with_references(&[id], &[], &id_causes).unwrap(); }
                _ => unreachable!(),
            }
            assert_eq!(store.edge_overrides().unwrap(), [EdgeOverride { hidden: edge_key, causes: passed }], "{operation}");
        } else {
            let row = store.pending_references_after(0, 10, None).unwrap().into_iter().next();
            let expected = match operation {
                "park_references_by_key" => { store.park_references_by_key(&[reference_key.clone()], &reference_causes).unwrap(); passed }
                "delete_references_by_key" => { store.delete_references_by_key(&[reference_key.clone()], &reference_causes).unwrap(); passed }
                "park_references" => {
                    let row = row.unwrap();
                    store.park_references(&[row.clone()], &HideCauses::from([(row.row_id.unwrap(), passed.clone())])).unwrap();
                    passed
                }
                "delete_references_by_row_id" => {
                    let id = row.unwrap().row_id.unwrap();
                    store.delete_references_by_row_id(&[id], &HideCauses::from([(id, passed.clone())])).unwrap();
                    passed
                }
                "persist_resolve_batch" => {
                    let id = row.unwrap().row_id.unwrap();
                    store.persist_resolve_batch(&[], &[id], &[], &HideCauses::from([(id, passed.clone())])).unwrap();
                    passed
                }
                "requeue_names" => {
                    store.requeue_parked_references(Some(&["tail"])).unwrap();
                    BTreeSet::from([OverrideCause::Name("tail".into())])
                }
                "requeue_retryable" => {
                    store.requeue_retryable_parked_references(&["tail"], 10, 10).unwrap();
                    BTreeSet::from([OverrideCause::Name("tail".into())])
                }
                "requeue_language" => {
                    let reach = BTreeSet::from([OverrideCause::ModuleConfigurationFile("Cargo.toml".into())]);
                    store.requeue_parked_references_by_language(Language::Rust, None, &reach).unwrap();
                    reach
                }
                "requeue_files" => {
                    let reach = BTreeSet::from([OverrideCause::ModuleConfigurationFile("Cargo.toml".into())]);
                    store.requeue_parked_references_in_files(&["a.rs".into()], &reach, None).unwrap();
                    reach
                }
                _ => unreachable!(),
            };
            assert_eq!(store.reference_overrides().unwrap(), [ReferenceOverride { hidden: reference_key, causes: expected }], "{operation}");
        }
        assert!(store.edge_overrides().unwrap().iter().all(|entry| !entry.causes.is_empty()), "{operation}");
        assert!(store.reference_overrides().unwrap().iter().all(|entry| !entry.causes.is_empty()), "{operation}");
    }
}

#[test]
fn second_hide_write_over_a_hidden_key_unions_its_causes() {
    let mut failures = Vec::new();
    for (kind, operation, causes_kind) in [
        ("edge", "delete", "added"),
        ("edge", "replace", "added"),
        ("reference-key", "delete", "added"),
        ("reference-key", "park", "added"),
        ("reference-id", "delete", "added"),
        ("reference-id", "park", "added"),
        ("edge", "delete", "missing"),
        ("edge", "delete", "empty"),
        ("reference-key", "delete", "missing"),
        ("reference-key", "delete", "empty"),
        ("reference-id", "delete", "missing"),
        ("reference-id", "delete", "empty"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = TempDir::new("second-hide-causes");
            let base = Store::open_writer(&dir.index()).unwrap();
            let edge = call("a", "b", Some(3));
            let reference = reference("a", "pkg.tail", "a.rs");
            base.write_batch(&StoreBatch {
                nodes: &[node("a", "a", "a.rs", 1), node("b", "b", "b.rs", 1)],
                files: &[file("a.rs", "a"), file("b.rs", "b")],
                edges: std::slice::from_ref(&edge),
                references: std::slice::from_ref(&reference),
            }).unwrap();
            base.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
            let store = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
            let initial = BTreeSet::from([OverrideCause::Name("a".into())]);

            if kind == "edge" {
                let key = EdgeKey::from(&edge);
                store.delete_edges_by_key(&[key.clone()], &HideCauses::from([(key.clone(), initial)])).unwrap();
                let mut causes = HideCauses::new();
                if causes_kind == "added" {
                    causes.insert(key.clone(), BTreeSet::from([OverrideCause::ModuleConfigurationFile("Cargo.toml".into())]));
                } else if causes_kind == "empty" {
                    causes.insert(key.clone(), BTreeSet::new());
                }
                match operation {
                    "delete" => { store.delete_edges_by_key(&[key.clone()], &causes).unwrap(); }
                    "replace" => { store.replace_edges_by_key_with_references(&[key.clone()], &[], &causes).unwrap(); }
                    _ => unreachable!(),
                }
                let expected = if causes_kind == "added" {
                    BTreeSet::from([OverrideCause::Name("a".into()), OverrideCause::ModuleConfigurationFile("Cargo.toml".into())])
                } else {
                    BTreeSet::from([OverrideCause::Name("a".into())])
                };
                assert_eq!(store.edge_overrides().unwrap(), [EdgeOverride { hidden: key, causes: expected }]);
            } else {
                let key = ReferenceKey::from(&reference);
                if kind == "reference-key" {
                    store.park_references_by_key(&[key.clone()], &HideCauses::from([(key.clone(), initial)])).unwrap();
                    let mut causes = HideCauses::new();
                    if causes_kind == "added" {
                        causes.insert(key.clone(), BTreeSet::from([OverrideCause::UnpairedNode("n".into())]));
                    } else if causes_kind == "empty" {
                        causes.insert(key.clone(), BTreeSet::new());
                    }
                    match operation {
                        "delete" => { store.delete_references_by_key(&[key.clone()], &causes).unwrap(); }
                        "park" => { store.park_references_by_key(&[key.clone()], &causes).unwrap(); }
                        _ => unreachable!(),
                    }
                } else {
                    let row = store.pending_references_after(0, 10, None).unwrap().into_iter().next().unwrap();
                    store.park_references(&[row.clone()], &HideCauses::from([(row.row_id.unwrap(), initial)])).unwrap();
                    let row = store.failed_references_with_full_name(&["pkg.tail"]).unwrap().into_iter().next().unwrap().0;
                    let id = row.row_id.unwrap();
                    let mut causes = HideCauses::new();
                    if causes_kind == "added" {
                        causes.insert(id, BTreeSet::from([OverrideCause::Name("b".into())]));
                    } else if causes_kind == "empty" {
                        causes.insert(id, BTreeSet::new());
                    }
                    match operation {
                        "delete" => { store.delete_references_by_row_id(&[id], &causes).unwrap(); }
                        "park" => { store.park_references(&[row], &causes).unwrap(); }
                        _ => unreachable!(),
                    }
                }
                let expected = match (kind, causes_kind) {
                    ("reference-key", "added") => BTreeSet::from([OverrideCause::Name("a".into()), OverrideCause::UnpairedNode("n".into())]),
                    ("reference-id", "added") => BTreeSet::from([OverrideCause::Name("a".into()), OverrideCause::Name("b".into())]),
                    _ => BTreeSet::from([OverrideCause::Name("a".into())]),
                };
                assert_eq!(store.reference_overrides().unwrap(), [ReferenceOverride { hidden: key, causes: expected }]);
            }
        });
        if result.is_err() {
            failures.push((kind, operation, causes_kind));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn delete_edges_by_key_keeps_each_keys_causes() {
    let dir = TempDir::new("hide-separate-causes");
    let base = Store::open_writer(&dir.index()).unwrap();
    let edges = [call("a", "b", Some(1)), call("a", "b", Some(2))];
    base.write_batch(&StoreBatch { nodes: &[node("a", "a", "a.rs", 1), node("b", "b", "b.rs", 1)], edges: &edges, ..Default::default() }).unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
    let keys = [EdgeKey::from(&edges[0]), EdgeKey::from(&edges[1])];
    let first = BTreeSet::from([OverrideCause::Name("first".into())]);
    let second = BTreeSet::from([OverrideCause::Name("second".into())]);
    layer.delete_edges_by_key(&keys, &HideCauses::from([(keys[0].clone(), first.clone()), (keys[1].clone(), second.clone())])).unwrap();
    let overrides = layer.edge_overrides().unwrap();
    assert_eq!(overrides.len(), 2);
    assert!(overrides.contains(&EdgeOverride { hidden: keys[0].clone(), causes: first }));
    assert!(overrides.contains(&EdgeOverride { hidden: keys[1].clone(), causes: second }));
}

#[test]
fn hides_without_causes_are_refused_without_writes() {
    for (kind, empty_entry) in [("edge", false), ("edge", true), ("reference", false), ("reference", true)] {
        let dir = TempDir::new("hide-without-causes");
        let base = Store::open_writer(&dir.index()).unwrap();
        let edge = call("a", "b", Some(1));
        let reference = reference("a", "tail", "a.rs");
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "a", "a.rs", 1), node("b", "b", "b.rs", 1)],
            edges: std::slice::from_ref(&edge), references: std::slice::from_ref(&reference), ..Default::default()
        }).unwrap();
        let store = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        if kind == "edge" {
            let key = EdgeKey::from(&edge);
            let mut causes = HideCauses::new();
            if empty_entry { causes.insert(key.clone(), BTreeSet::new()); }
            assert!(matches!(store.delete_edges_by_key(&[key], &causes), Err(StoreError::HideWithoutCause { .. })));
            assert!(store.edge_overrides().unwrap().is_empty());
            assert_eq!(store.edges_out("a", &[]).unwrap(), [edge]);
        } else {
            let key = ReferenceKey::from(&reference);
            let mut causes = HideCauses::new();
            if empty_entry { causes.insert(key.clone(), BTreeSet::new()); }
            assert!(matches!(store.delete_references_by_key(&[key], &causes), Err(StoreError::HideWithoutCause { .. })));
            assert!(store.reference_overrides().unwrap().is_empty());
            assert_eq!(store.pending_references_after(0, 10, None).unwrap().len(), 1);
        }
    }
}

#[test]
fn requeue_without_reach_does_not_copy_base_rows() {
    for operation in ["names", "language"] {
        let dir = TempDir::new("requeue-without-reach");
        let base = Store::open_writer(&dir.index()).unwrap();
        let reference = reference("a", "pkg.tail", "a.rs");
        base.write_batch(&StoreBatch { nodes: &[node("a", "a", "a.rs", 1)], references: &[reference.clone()], ..Default::default() }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&reference)], &HideCauses::new()).unwrap();
        let path = dir.join("overlay.db");
        let store = LayeredStore::create(&path, Box::new(base)).unwrap().into_store();
        match operation {
            "names" => { store.requeue_parked_references(None).unwrap(); }
            "language" => { store.requeue_parked_references_by_language(Language::Rust, None, &BTreeSet::new()).unwrap(); }
            _ => unreachable!(),
        }
        assert!(store.reference_overrides().unwrap().is_empty(), "{operation}");
        assert!(store.pending_references_after(0, 10, None).unwrap().is_empty(), "{operation}");
        let overlay = rusqlite::Connection::open(path).unwrap();
        let copied: i64 = overlay.query_row("SELECT count(*) FROM unresolved_refs", [], |row| row.get(0)).unwrap();
        assert_eq!(copied, 0, "{operation}");
    }
}
