// codechi:test rit
//! Longer than its code: its fixture writes a base and an overlay holding in-place copies and a replaced node, by store
//! writes and a few raw rows.

use std::collections::{BTreeMap, BTreeSet};

use persistence_kit::{Column, StoragePredicate, TypedValue};
use shared::{Node, UnresolvedReference};
use crate::database::test_store::{file, node, reference, writer};
use crate::test_dir::TestDir;
use crate::layer_file::OverrideCause;
use crate::{HideCauses, LayeredStore, ReferenceKey, ReferenceReads, ReferenceWrites, Store, StoreBatch, StoreError};

pub(super) struct Fixture {
    pub _dir: TestDir,
    pub layer: LayeredStore,
    pub oracle: Store,
    pub base_id: i64,
}

pub(super) fn fixture(label: &str) -> Fixture {
    let (dir, base) = writer(label);
    let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
    let base_nodes = [node("b", "base", "b.ts", 1), node("old", "old", "a.ts", 1), node("gone", "gone", "d.ts", 1)];
    let refs = [
        reference("b", "pkg.keep", "b.ts"), reference("old", "pkg.hidden", "a.ts"),
        reference("gone", "pkg.tomb", "d.ts"), reference("b", "pkg.replace", "b.ts"),
        reference("b", "pkg.copied", "b.ts"), reference("b", "pkg.pending", "b.ts"),
        reference("ghost", "pkg.orphan", "ghost.ts"),
    ];
    base.write_batch(&StoreBatch { nodes: &base_nodes, references: &refs, files: &[file("a.ts", "old"), file("b.ts", "base"), file("d.ts", "gone")], ..Default::default() }).unwrap();
    let keys: Vec<_> = [0, 1, 2, 3, 6].iter().map(|&i| ReferenceKey::from(&refs[i])).collect();
    base.park_references_by_key(&keys, &HideCauses::new()).unwrap();
    let base_id = base.failed_references_from_nodes(&["b"], &[shared::ReferenceKind::Edge(shared::EdgeKind::Calls)]).unwrap()[0].row_id.unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    let mut replacement = refs[3].clone();
    replacement.candidates = Some(vec!["replacement".into()]);
    let overlay_refs = [replacement.clone(), reference("new", "pkg.new", "a.ts")];
    let new_node = node("new", "new", "a.ts", 1);
    layer.overlay.write_batch(&StoreBatch { nodes: &[new_node.clone()], references: &overlay_refs, files: &[file("a.ts", "new")], ..Default::default() }).unwrap();
    layer.overlay.park_references_by_key(&overlay_refs.iter().map(ReferenceKey::from).collect::<Vec<_>>(), &HideCauses::new()).unwrap();
    ReferenceWrites::park_references_by_key(&layer, &[ReferenceKey::from(&refs[4])], &HideCauses::from([(ReferenceKey::from(&refs[4]), BTreeSet::from([OverrideCause::Name("pkg.copied".into())]))])).unwrap();
    layer.overlay.write_transaction(|rows| {
        let text = |s: &str| TypedValue::Text(s.to_owned());
        rows.insert("path_tombstones", BTreeMap::from([("path".into(), text("d.ts"))])).map_err(StoreError::Kit)?;
        rows.insert("reference_overrides", BTreeMap::from([
            ("from_node_id".into(), text("b")), ("reference_name".into(), text("pkg.replace")),
            ("reference_kind".into(), text("calls")), ("line".into(), TypedValue::Int(1)), ("col".into(), TypedValue::Int(2)),
        ])).map_err(StoreError::Kit)?;
        // The replacement stands for the copy a single index's in-place change makes: it answers for the key's base
        // row 0 (`copy_ordinal`).
        let replaced = StoragePredicate::Eq(Column::new("unresolved_refs", "reference_name"), text("pkg.replace"));
        rows.update("unresolved_refs", BTreeMap::from([("copy_ordinal".into(), TypedValue::Int(0))]), &replaced).map_err(StoreError::Kit)?;
        Ok(())
    }).unwrap();
    // Base row order: the in-place rows (`replacement`, then `copied`) answer with their base rows' ids.
    let merged_refs = [refs[0].clone(), replacement, refs[4].clone(), refs[5].clone(), refs[6].clone(), overlay_refs[1].clone()];
    oracle.write_batch(&StoreBatch { nodes: &[base_nodes[0].clone(), new_node], references: &merged_refs, files: &[file("b.ts", "base"), file("a.ts", "new")], ..Default::default() }).unwrap();
    let keys: Vec<_> = [0, 1, 2, 4, 5].iter().map(|&i| ReferenceKey::from(&merged_refs[i])).collect();
    oracle.park_references_by_key(&keys, &HideCauses::new()).unwrap();
    Fixture { _dir: dir, layer, oracle, base_id }
}

pub(super) fn without_ids(mut rows: Vec<(UnresolvedReference, Node)>) -> Vec<(UnresolvedReference, Node)> {
    for (row, _) in &mut rows { row.row_id = None; }
    rows
}

pub(super) fn orphan_stores(label: &str) -> (TestDir, Store, Store, i64) {
    let (dir, base) = writer(label);
    let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
    let reference = reference("ghost", "pkg.orphan", "ghost.ts");
    base.write_batch(&StoreBatch { references: &[reference.clone()], files: &[file("ghost.ts", "ghost")], ..Default::default() }).unwrap();
    base.park_references_by_key(&[ReferenceKey::from(&reference)], &HideCauses::new()).unwrap();
    let base_id = base.failed_references_by_full_name(&["pkg.orphan"]).unwrap()[0].row_id.unwrap();
    oracle.write_batch(&StoreBatch { nodes: &[node("ghost", "ghost", "ghost.ts", 1)], references: &[reference.clone()], files: &[file("ghost.ts", "ghost")], ..Default::default() }).unwrap();
    oracle.park_references_by_key(&[ReferenceKey::from(&reference)], &HideCauses::new()).unwrap();
    (dir, base, oracle, base_id)
}

mod integration {
    use super::*;

    #[test]
    fn zit_failed_named_pairs_base_reference_with_overlay_only_node() {
        let (dir, base, oracle, base_id) = orphan_stores("failed-named-overlay-node");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch { nodes: &[node("ghost", "ghost", "ghost.ts", 1)], ..Default::default() }).unwrap();
        let expected = ReferenceReads::failed_references_named(&oracle, &["orphan"]).unwrap();
        assert_eq!(expected.len(), 1);
        assert_eq!(expected[0].1.id, "ghost");
        let rows = ReferenceReads::failed_references_named(&layer, &["orphan"]).unwrap();
        assert_eq!(without_ids(rows.clone()), without_ids(expected));
        assert_eq!(rows[0].0.row_id, Some(base_id));
    }

    #[test]
    fn zit_failed_named_pairs_base_reference_with_replaced_merged_node() {
        let (dir, base) = writer("failed-named-replaced-node");
        let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
        let reference = reference("same", "pkg.target", "base.ts");
        let old = node("same", "old", "base.ts", 1);
        let moved = node("same", "new", "other.ts", 9);
        base.write_batch(&StoreBatch { nodes: &[old], files: &[file("base.ts", "base")], references: &[reference.clone()], ..Default::default() }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&reference)], &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch { nodes: &[moved.clone()], ..Default::default() }).unwrap();
        oracle.write_batch(&StoreBatch { nodes: &[moved], files: &[file("base.ts", "base")], references: &[reference.clone()], ..Default::default() }).unwrap();
        oracle.park_references_by_key(&[ReferenceKey::from(&reference)], &HideCauses::new()).unwrap();
        let rows = ReferenceReads::failed_references_named(&layer, &["target"]).unwrap();
        let expected_node = Node {
            id: "same".into(), kind: shared::NodeKind::Function, name: "new".into(),
            qualified_name: "other.ts::new".into(), file_path: "other.ts".into(),
            language: shared::Language::Typescript, start_line: 9, end_line: 11,
            start_column: 0, end_column: 1, docstring: None, signature: None,
            visibility: None, is_exported: Some(false), is_async: Some(false),
            is_static: Some(false), is_abstract: Some(false), decorators: None,
            type_parameters: None, return_type: None, updated_at: 1,
        };
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].1, expected_node);
        assert_eq!(without_ids(rows), without_ids(ReferenceReads::failed_references_named(&oracle, &["target"]).unwrap()));
    }

    #[test]
    fn zit_failed_named_matches_merged_view_and_pairs_base_nodes() {
        let f = fixture("failed-named-merged");
        let tails = ["replace", "orphan", "hidden", "tomb", "pending", "new", "keep", "copied", "keep", "unknown"];
        let rows = ReferenceReads::failed_references_named(&f.layer, &tails).unwrap();
        let expected = ReferenceReads::failed_references_named(&f.oracle, &tails).unwrap();
        assert_eq!(rows.iter().map(|(r, n)| (r.reference_name.as_str(), n.id.as_str())).collect::<Vec<_>>(), [("pkg.copied", "b"), ("pkg.keep", "b"), ("pkg.new", "new"), ("pkg.replace", "b")]);
        assert_eq!(rows[1].0.row_id, Some(f.base_id));
        assert!(rows[2].0.row_id.unwrap() >= (1_i64 << 40));
        assert_eq!(without_ids(rows), without_ids(expected));
        assert!(ReferenceReads::failed_references_named(&f.layer, &[]).unwrap().is_empty());
        assert!(ReferenceReads::failed_references_named(&f.layer, &["unknown"]).unwrap().is_empty());
    }
}
