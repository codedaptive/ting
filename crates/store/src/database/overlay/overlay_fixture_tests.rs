use std::collections::BTreeMap;

use persistence_kit::{Column, StoragePredicate, TypedValue};
use shared::EdgeKind;

use crate::database::test_store::{edge, file, node, reference, writer};
use crate::test_dir::TestDir;
use crate::{LayeredStore, Store, StoreBatch, StoreError};

pub(super) struct Fixture {
    pub _dir: TestDir,
    pub layer: LayeredStore,
    pub oracle: Store,
}

pub(super) fn fixture(label: &str) -> Fixture {
    let (dir, base) = writer(label);
    base.fill_search_counts().unwrap();
    let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
    oracle.fill_search_counts().unwrap();
    let old_nodes = [node("old-a", "match-a", "a.ts", 1), node("old-d", "match-b", "d.ts", 1)];
    let base_nodes = [node("b1", "match-c", "b.ts", 1), node("b2", "match-d", "b.ts", 2)];
    let base_edges = [
        edge("b1", "old-a", EdgeKind::Calls, Some(1)),
        edge("old-a", "b1", EdgeKind::Calls, Some(2)),
        edge("b1", "b2", EdgeKind::Calls, Some(3)),
        edge("b2", "b1", EdgeKind::References, Some(4)),
    ];
    let base_refs = [reference("old-a", "hidden", "a.ts"), reference("b1", "replace", "b.ts"), reference("b2", "keep", "b.ts")];
    base.write_batch(&StoreBatch {
        nodes: &[old_nodes[0].clone(), old_nodes[1].clone(), base_nodes[0].clone(), base_nodes[1].clone()],
        edges: &base_edges, references: &base_refs,
        files: &[file("a.ts", "old"), file("d.ts", "deleted"), file("b.ts", "base")],
    }).unwrap();
    let mut replacement = reference("b1", "replace", "b.ts");
    replacement.candidates = Some(vec!["replacement".into()]);
    oracle.write_batch(&StoreBatch {
        nodes: &base_nodes, edges: &[base_edges[0].clone(), base_edges[3].clone()], references: &[replacement.clone(), base_refs[2].clone()],
        files: &[file("b.ts", "base")],
    }).unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    let overlay_nodes = [node("new-a", "match-e", "a.ts", 1)];
    let overlay_edges = [base_edges[3].clone(), edge("new-a", "b1", EdgeKind::Calls, Some(5))];
    let overlay_refs = [replacement, reference("new-a", "new", "a.ts")];
    let overlay_files = [file("a.ts", "new")];
    let batch = StoreBatch { nodes: &overlay_nodes, edges: &overlay_edges, references: &overlay_refs, files: &overlay_files };
    layer.overlay.write_batch(&batch).unwrap();
    oracle.write_batch(&StoreBatch { references: &overlay_refs[1..], ..batch }).unwrap();
    layer.overlay.write_transaction(|rows| {
        let text = |s: &str| TypedValue::Text(s.to_owned());
        rows.insert("path_tombstones", BTreeMap::from([("path".into(), text("d.ts"))])).map_err(StoreError::Kit)?;
        rows.insert("edge_overrides", BTreeMap::from([
            ("source".into(), text("b1")), ("target".into(), text("b2")), ("kind".into(), text("calls")),
            ("line".into(), TypedValue::Int(3)), ("col".into(), TypedValue::Int(-1)),
        ])).map_err(StoreError::Kit)?;
        rows.insert("reference_overrides", BTreeMap::from([
            ("from_node_id".into(), text("b1")), ("reference_name".into(), text("replace")),
            ("reference_kind".into(), text("calls")), ("line".into(), TypedValue::Int(1)), ("col".into(), TypedValue::Int(2)),
        ])).map_err(StoreError::Kit)?;
        // The replacement stands for the copy a single index's in-place change makes: it answers for the key's base
        // row 0 (`copy_ordinal`).
        let replaced = StoragePredicate::Eq(Column::new("unresolved_refs", "reference_name"), text("replace"));
        rows.update("unresolved_refs", BTreeMap::from([("copy_ordinal".into(), TypedValue::Int(0))]), &replaced).map_err(StoreError::Kit)?;
        Ok(())
    }).unwrap();
    layer.layer_transaction(|_| Ok(())).unwrap();
    Fixture { _dir: dir, layer, oracle }
}
