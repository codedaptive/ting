// codechi:test rit
mod integration {
    use std::collections::BTreeMap;
    use persistence_kit::TypedValue;
    use shared::{EdgeKind, ReferenceKind};
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::{CatalogReads, EdgeReads, FileReads, LayeredStore, NodeReads, ReferenceReads, Store, StoreBatch, StoreError};

    #[test]
    fn zit_top_layer_hides_middle_rows_and_pages_with_depth_two_ids() {
        let (dir, base) = writer("merged-three-deep");
        let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
        let base_nodes = [node("b", "base", "b.ts", 1)];
        let base_files = [file("b.ts", "base")];
        let base_refs = [reference("b", "base-ref", "b.ts")];
        let base_batch = StoreBatch { nodes: &base_nodes, files: &base_files, references: &base_refs, ..Default::default() };
        base.write_batch(&base_batch).unwrap();
        oracle.write_batch(&base_batch).unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let middle_nodes = [node("gone", "gone", "gone.ts", 1), node("m", "middle", "m.ts", 1)];
        let middle_files = [file("gone.ts", "gone"), file("m.ts", "middle")];
        let middle_edges = [edge("gone", "b", EdgeKind::Calls, Some(1)), edge("m", "b", EdgeKind::Calls, Some(2))];
        let middle_refs = [reference("gone", "hidden-ref", "gone.ts"), reference("m", "middle-ref", "m.ts")];
        middle.overlay.write_batch(&StoreBatch { nodes: &middle_nodes, files: &middle_files, edges: &middle_edges, references: &middle_refs }).unwrap();
        oracle.write_batch(&StoreBatch { nodes: &[middle_nodes[1].clone()], files: &[middle_files[1].clone()], references: &[middle_refs[1].clone()], ..Default::default() }).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        top.overlay.write_transaction(|rows| {
            let text = |s: &str| TypedValue::Text(s.into());
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), text("gone.ts"))])).map_err(StoreError::Kit)?;
            rows.insert("edge_overrides", BTreeMap::from([("source".into(), text("m")), ("target".into(), text("b")), ("kind".into(), text("calls")), ("line".into(), TypedValue::Int(2)), ("col".into(), TypedValue::Int(-1))])).map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        let top_nodes = [node("t", "top", "t.ts", 1)];
        let top_files = [file("t.ts", "top")];
        let top_refs = [reference("t", "top-ref", "t.ts")];
        let top_batch = StoreBatch { nodes: &top_nodes, files: &top_files, references: &top_refs, ..Default::default() };
        top.overlay.write_batch(&top_batch).unwrap();
        oracle.write_batch(&top_batch).unwrap();
        assert_eq!(top.all_files().unwrap(), oracle.all_files().unwrap());
        assert_eq!(top.nodes_by_file("gone.ts").unwrap(), oracle.nodes_by_file("gone.ts").unwrap());
        assert!(top.node_by_id("gone").unwrap().is_none());
        assert_eq!(top.edges_of_kind(&[]).unwrap(), oracle.edges_of_kind(&[]).unwrap());
        assert!(top.references_from("gone", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().is_empty());
        let mut after = 0;
        let mut catalog = Vec::new();
        loop {
            let page = top.node_catalog_after(after, 1).unwrap();
            if page.is_empty() { break; }
            assert!(page[0].row_id > after);
            after = page[0].row_id;
            catalog.extend(page);
        }
        assert_eq!(catalog.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["b", "m", "t"]);
        assert!(catalog[2].row_id >= (2_i64 << 40));
        let mut after = 0;
        let mut refs = Vec::new();
        loop {
            let page = top.pending_references_after(after, 1, None).unwrap();
            if page.is_empty() { break; }
            assert!(page[0].row_id.unwrap() > after);
            after = page[0].row_id.unwrap();
            refs.extend(page);
        }
        assert_eq!(refs.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["base-ref", "middle-ref", "top-ref"]);
        assert!(refs[2].row_id.unwrap() >= (2_i64 << 40));
    }
}
