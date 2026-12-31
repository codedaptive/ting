// codechi:test zit
mod integration {
    use shared::EdgeKind;

    use super::super::drop_merged_file::drop_merged_file;
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::test_dir::TestDir;
    use crate::{FileReads, LayeredStore, Store, StoreBatch, StoreError};

    /// A base with `a1` and `a2` at `a.ts` and `b` at `b.ts`; the overlay holds `o` at `o.ts`, an edge `b -> a1`, an
    /// edge `o -> b` and references from `a1` and from `b`.
    fn layer(label: &str) -> (TestDir, LayeredStore) {
        let (dir, base) = writer(label);
        let nodes = [node("a1", "one", "a.ts", 1), node("a2", "two", "a.ts", 5), node("b", "beta", "b.ts", 1)];
        let files = [file("a.ts", "a"), file("b.ts", "b")];
        base.write_batch(&StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let overlay_nodes = [node("o", "other", "o.ts", 1)];
        let edges = [edge("b", "a1", EdgeKind::Calls, Some(2)), edge("o", "b", EdgeKind::Calls, Some(3))];
        let refs = [reference("a1", "x.y", "a.ts"), reference("b", "z", "b.ts")];
        let batch = StoreBatch { nodes: &overlay_nodes, edges: &edges, references: &refs, files: &[file("o.ts", "o")] };
        layer.overlay.write_batch(&batch).unwrap();
        (dir, layer)
    }

    fn tombstones(layer: &LayeredStore) -> usize {
        layer.overlay.rows().query_projected("path_tombstones", &["path"], None, &[], None, None).unwrap().len()
    }

    #[test]
    fn zit_a_base_path_counts_its_nodes_drops_overlay_rows_at_them_and_is_tombstoned() {
        let (_dir, layer) = layer("drop-merged-base");
        let shadow = layer.write_shadow().unwrap();
        let deleted = layer.overlay.write_transaction(|rows| drop_merged_file(rows, &*layer.base, &shadow, "a.ts", false));
        assert_eq!(deleted.unwrap(), 2);
        assert!(layer.overlay.edges_out("b", &[]).unwrap().is_empty());
        assert!(layer.overlay.references_from("a1", &[shared::ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().is_empty());
        assert_eq!(layer.overlay.references_from("b", &[shared::ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().len(), 1);
        assert_eq!(tombstones(&layer), 1);
    }

    #[test]
    fn zit_a_held_path_is_not_tombstoned() {
        let (_dir, layer) = layer("drop-merged-held");
        let shadow = layer.write_shadow().unwrap();
        let deleted = layer.overlay.write_transaction(|rows| drop_merged_file(rows, &*layer.base, &shadow, "a.ts", true));
        assert_eq!(deleted.unwrap(), 2);
        assert_eq!(tombstones(&layer), 0);
    }

    #[test]
    fn zit_an_overlay_path_counts_its_overlay_nodes_and_a_path_nobody_holds_writes_nothing() {
        let (_dir, layer) = layer("drop-merged-overlay");
        let shadow = layer.write_shadow().unwrap();
        let deleted = layer.overlay.write_transaction(|rows| drop_merged_file(rows, &*layer.base, &shadow, "o.ts", false));
        assert_eq!(deleted.unwrap(), 1);
        assert!(layer.overlay.edges_out("o", &[]).unwrap().is_empty());
        assert_eq!(tombstones(&layer), 0);
        let shadow = layer.write_shadow().unwrap();
        let deleted = layer.overlay.write_transaction(|rows| drop_merged_file(rows, &*layer.base, &shadow, "none.ts", false));
        assert_eq!(deleted.unwrap(), 0);
        assert_eq!(tombstones(&layer), 0);
    }

    #[test]
    fn zit_hidden_base_files_and_nodes_each_require_a_tombstone() {
        for (path, batch) in [
            ("a.ts", StoreBatch { files: &[file("a.ts", "a")], ..Default::default() }),
            ("n.ts", StoreBatch { nodes: &[node("n", "name", "n.ts", 1)], ..Default::default() }),
        ] {
            let (dir, base) = writer(path);
            base.write_batch(&batch).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            layer.overlay.write_batch(&StoreBatch { files: &[file(path, "new")], ..Default::default() }).unwrap();
            let shadow = layer.write_shadow().unwrap();
            assert!(shadow.hides_content(path), "{path}");
            let deleted = layer.overlay.write_transaction(|rows| drop_merged_file(rows, &*layer.base, &shadow, path, false));
            assert_eq!(deleted.unwrap(), 0, "{path}");
            assert_eq!(tombstones(&layer), 1, "{path}");
        }
    }

    #[test]
    fn zit_a_stale_pin_allows_tombstoning_a_new_base_file() {
        let (dir, base) = writer("drop-merged-stale");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let writer = Store::open_writer(layer.base.layer_id().path()).unwrap();
        writer.write_batch(&StoreBatch { files: &[file("base.ts", "base")], ..Default::default() }).unwrap();
        assert!(matches!(layer.all_files(), Err(StoreError::StaleLayer { .. })));
        let shadow = layer.write_shadow().unwrap();
        let deleted = layer.overlay.write_transaction(|rows| drop_merged_file(rows, &*layer.base, &shadow, "base.ts", false));
        assert_eq!(deleted.unwrap(), 0);
        assert_eq!(tombstones(&layer), 1);
    }
}
