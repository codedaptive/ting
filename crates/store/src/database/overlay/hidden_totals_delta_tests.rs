mod integration {
    use persistence_kit::RowStore;
    use shared::{EdgeKind, Language};

    use super::super::hidden_totals_delta::hidden_totals_delta;
    use super::super::hide_base_edge::hide_base_edge;
    use super::super::hide_base_reference::hide_base_reference;
    use super::super::recording_rows::RecordingRows;
    use super::super::tombstone_path::tombstone_path;
    use crate::database::keys::{EdgeKey, ReferenceKey};
    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{edge, file, node, reference, seeded};
    use crate::database::writes::write_rows::write_rows;
    use crate::{LayeredStore, StoreBatch};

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
                    "override" => { hide_base_edge(&rows, &EdgeKey::from(&edge("a2", "b1", EdgeKind::Calls, Some(6))))?; }
                    "reference override" => {
                        hide_base_reference(&rows, &ReferenceKey::from(&pending))?;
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
}
