// codechi:test zit
mod integration {
    use std::collections::{BTreeMap, BTreeSet};

    use persistence_kit::{RowStore, TypedValue};
    use shared::{EdgeKind, Language};

    use super::super::hidden_totals_delta::hidden_totals_delta;
    use super::super::hide_base_edge::hide_base_edge;
    use super::super::hide_base_reference::hide_base_reference;
    use super::super::recording_rows::RecordingRows;
    use super::super::read_hidden_totals::read_hidden_totals;
    use super::super::tombstone_path::tombstone_path;
    use crate::database::keys::{EdgeKey, ReferenceKey};
    use crate::database::query::text_eq::text_eq;
    use crate::database::search_counts::delete_node_search_counts::delete_node_search_counts;
    use crate::database::test_store::{edge, file, node, reference, seeded, writer};
    use crate::database::writes::write_rows::write_rows;
    use crate::layer_file::{EdgeOverride, LayerFileWrites, OverrideCause};
    use crate::test_dir::TestDir;
    use crate::{FileWrites, LayeredStore, NodePair, StoreBatch};

    #[test]
    fn hidden_totals_delta_matches_full_after_each_write() {
        let (dir, base) = seeded("delta");
        let pending = reference("a1", "store.get", "a.ts");
        base.write_batch(&StoreBatch { references: std::slice::from_ref(&pending), ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("delta.db"), Box::new(base)).unwrap();
        let duplicate = edge("a1", "b1", EdgeKind::Calls, Some(2));
        let mut stat = file("a.ts", "ha");
        stat.language = Language::Rust;
        let mut stored = layer.full_hidden_totals().unwrap();
        for case in ["stat", "replace id", "duplicate", "override", "reference override", "copy", "park", "changed file", "replace rows",
            "tombstone", "return a", "return b", "insert delete"] {
            let delta = layer.overlay.write_transaction(|inner| {
                let rows = RecordingRows::new(inner, true);
                let remove = |table, column, value| rows.delete(table, &text_eq(table, column, value)).unwrap();
                let write = |batch: StoreBatch<'_>| write_rows(&rows, &batch).unwrap();
                match case {
                    "stat" => { write(StoreBatch { files: std::slice::from_ref(&stat), ..Default::default() }); }
                    "replace id" => { write(StoreBatch { nodes: &[node("b1", "moved", "c.ts", 1)], ..Default::default() }); }
                    "duplicate" => { write(StoreBatch { edges: std::slice::from_ref(&duplicate), ..Default::default() }); }
                    "override" => { hide_base_edge(&rows, &EdgeKey::from(&edge("a2", "b1", EdgeKind::Calls, Some(6))), &BTreeSet::from([OverrideCause::Name("b1".into())]))?; }
                    "reference override" => {
                        hide_base_reference(&rows, &ReferenceKey::from(&pending), &BTreeSet::from([OverrideCause::Name("get".into())]))?;
                    }
                    "copy" => {
                        write(StoreBatch { references: std::slice::from_ref(&pending), ..Default::default() });
                    }
                    "park" => {
                        let failed = crate::database::writes::parked_values::parked_values(&pending.reference_name, pending.reference_kind);
                        rows.update("unresolved_refs", failed, &text_eq("unresolved_refs", "from_node_id", "a1")).unwrap();
                    }
                    "changed file" => { write(StoreBatch { files: &[file("a.ts", "new")], ..Default::default() }); }
                    "replace rows" => {
                        remove("files", "path", "a.ts");
                        write(StoreBatch { files: &[file("a.ts", "ha")], nodes: &[node("a1", "changed", "a.ts", 1)], ..Default::default() });
                    }
                    "tombstone" => { tombstone_path(&rows, "b.ts")?; }
                    "return a" => {
                        remove("files", "path", "a.ts");
                        remove("nodes", "file_path", "a.ts");
                        remove("reference_overrides", "from_node_id", "a1");
                        remove("edge_overrides", "source", "a2");
                        remove("edges", "source", "a1");
                    }
                    "return b" => { remove("path_tombstones", "path", "b.ts"); }
                    "insert delete" => {
                        tombstone_path(&rows, "a.ts")?;
                        remove("path_tombstones", "path", "a.ts");
                    }
                    _ => unreachable!(),
                }
                let region = rows.finish();
                assert!(!region.gave_up);
                hidden_totals_delta(&layer.overlay, &*layer.base, &region)
            }).unwrap();
            stored.add(&delta);
            assert_eq!(stored, layer.full_hidden_totals().unwrap(), "{case}");
        }
    }

    fn paired_layer(label: &str) -> (TestDir, LayeredStore) {
        let (dir, base) = writer(label);
        let nodes = [node("a1", "a1", "a.ts", 1), node("a2", "a2", "a.ts", 2), node("b1", "b1", "b.ts", 1)];
        let edges = [
            edge("b1", "a1", EdgeKind::Calls, Some(1)),
            edge("b1", "a2", EdgeKind::Calls, Some(2)),
            edge("b1", "a2", EdgeKind::Calls, Some(3)),
            edge("b1", "a2", EdgeKind::Calls, Some(4)),
            edge("b1", "a1", EdgeKind::Calls, Some(5)),
        ];
        base.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &[file("a.ts", "old"), file("b.ts", "b")], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("paired.db"), Box::new(base)).unwrap();
        layer.write_batch(&StoreBatch {
            files: &[file("a.ts", "new")],
            nodes: &[node("l1", "a1", "a.ts", 1), node("l2", "a2", "a.ts", 2)],
            ..Default::default()
        }).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            edges: &[edge("b1", "l1", EdgeKind::Calls, Some(1)), edge("b1", "l2", EdgeKind::Calls, Some(3))],
            ..Default::default()
        }).unwrap();
        layer.replace_node_pairs("a.ts", &[NodePair { layer_node_id: "l2".into(), base_node_id: "a2".into() }]).unwrap();
        (dir, layer)
    }

    #[test]
    fn hidden_totals_delta_matches_full_on_a_paired_layer() {
        let (_dir, layer) = paired_layer("delta-pairs");
        let mut stored = layer.full_hidden_totals().unwrap();
        for case in ["pair", "own duplicate into a paired node", "override", "unpair", "layer node gone", "re-pair", "return"] {
            let delta = layer.overlay.write_transaction(|inner| {
                let rows = RecordingRows::new(inner, true);
                let remove = |table, column, value| rows.delete(table, &text_eq(table, column, value)).unwrap();
                let write = |batch: StoreBatch<'_>| write_rows(&rows, &batch).unwrap();
                let pair = |layer_id: &str, base_id: &str| {
                    rows.insert("layer_node_pairs", BTreeMap::from([
                        ("layer_node_id".into(), TypedValue::Text(layer_id.into())),
                        ("base_node_id".into(), TypedValue::Text(base_id.into())),
                    ])).unwrap();
                };
                match case {
                    "pair" => {
                        remove("edge_override_causes", "target", "a1");
                        remove("edge_overrides", "target", "a1");
                        pair("l1", "a1");
                    }
                    "own duplicate into a paired node" => { write(StoreBatch {
                        edges: &[edge("b1", "l2", EdgeKind::Calls, Some(2))], ..Default::default()
                    }); }
                    "override" => { hide_base_edge(&rows, &EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, Some(4))), &BTreeSet::from([OverrideCause::Name("a2".into())]))?; }
                    "unpair" => { remove("layer_node_pairs", "base_node_id", "a1"); }
                    "layer node gone" => {
                        remove("nodes", "id", "l2");
                        delete_node_search_counts(&rows, "l2")?;
                    }
                    "re-pair" => {
                        remove("layer_node_pairs", "base_node_id", "a2");
                        write(StoreBatch { nodes: &[node("l2", "a2", "a.ts", 2)], ..Default::default() });
                        pair("l2", "a2");
                    }
                    "return" => {
                        remove("files", "path", "a.ts");
                        remove("nodes", "file_path", "a.ts");
                        remove("layer_node_pairs", "base_node_id", "a2");
                        remove("edge_overrides", "target", "a2");
                    }
                    _ => unreachable!(),
                }
                let region = rows.finish();
                assert!(!region.gave_up, "{case}");
                hidden_totals_delta(&layer.overlay, &*layer.base, &region)
            }).unwrap();
            let before = stored.clone();
            stored.add(&delta);
            let full = layer.full_hidden_totals().unwrap();
            assert_ne!(before, full, "{case} must change hidden totals");
            assert_eq!(stored, full, "{case}");
        }
    }

    #[test]
    fn paired_layer_api_writes_keep_stored_hidden_totals_current() {
        let (_dir, layer) = paired_layer("api-pairs");
        for case in ["replace_node_pairs", "replace_edge_overrides", "return_paths_to_base"] {
            match case {
                "replace_node_pairs" => {
                    layer.replace_node_pairs("a.ts", &[
                        NodePair { layer_node_id: "l1".into(), base_node_id: "a1".into() },
                        NodePair { layer_node_id: "l2".into(), base_node_id: "a2".into() },
                    ]).unwrap();
                }
                "replace_edge_overrides" => {
                    layer.replace_edge_overrides(&[EdgeOverride {
                        hidden: EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, Some(4))),
                        causes: [OverrideCause::Name("a2".into())].into_iter().collect(),
                    }]).unwrap();
                }
                "return_paths_to_base" => { layer.return_paths_to_base(&["a.ts"]).unwrap(); }
                _ => unreachable!(),
            }
            let (_, stored) = read_hidden_totals(layer.overlay.rows().as_ref()).unwrap().unwrap();
            assert_eq!(stored, layer.full_hidden_totals().unwrap(), "{case}");
        }
    }
}
