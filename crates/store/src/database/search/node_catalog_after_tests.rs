// codechi:test rit
//! `Store::node_catalog_after`: row order across batches, pages, and what moves a node in that order.

mod integration {
    use crate::database::test_store::file;
    use crate::database::test_store::node;
    use crate::database::test_store::seeded;
    use crate::database::Store;
    use crate::database::StoreBatch;

    fn write_nodes(store: &Store, nodes: &[::shared::Node], path: &str) {
        let files = [file(path, "h")];
        store
            .write_batch(&StoreBatch {
                nodes,
                files: &files,
                ..StoreBatch::default()
            })
            .expect("write");
    }

    /// Every node id, read in pages of `page`.
    fn catalog_ids(store: &Store, page: usize) -> Vec<String> {
        let (mut ids, mut after) = (Vec::new(), 0);
        loop {
            let rows = store.node_catalog_after(after, page).expect("read");
            let Some(last) = rows.last() else {
                return ids;
            };
            assert!(rows.len() <= page);
            after = last.row_id;
            ids.extend(rows.into_iter().map(|n| n.id));
        }
    }

    #[test]
    fn zit_reads_every_node_in_insertion_order_with_its_catalog_columns() {
        let (_dir, store) = seeded("catalog-order");
        write_nodes(&store, &[node("c0", "zeta", "c.ts", 9)], "c.ts");
        let first = store.node_catalog_after(0, 10).expect("read");
        let ids: Vec<&str> = first.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, ["a1", "a2", "b1", "c0"]);
        assert!(first.windows(2).all(|w| w[0].row_id < w[1].row_id));
        let c0 = &first[3];
        assert_eq!(
            (
                c0.name.as_str(),
                c0.qualified_name.as_str(),
                c0.file_path.as_str()
            ),
            ("zeta", "c.ts::zeta", "c.ts")
        );
    }

    #[test]
    fn zit_pages_continue_after_the_last_row_id_and_end_empty() {
        let (_dir, store) = seeded("catalog-pages");
        assert_eq!(catalog_ids(&store, 1), ["a1", "a2", "b1"]);
        assert_eq!(catalog_ids(&store, 2), ["a1", "a2", "b1"]);
        let last = store.node_catalog_after(0, 10).expect("read")[2].row_id;
        assert!(store.node_catalog_after(last, 10).expect("read").is_empty());
    }

    #[test]
    fn zit_a_replaced_node_keeps_its_place_and_a_rewritten_file_moves_last() {
        let (_dir, store) = seeded("catalog-replace");
        write_nodes(&store, &[node("a1", "alpha2", "a.ts", 1)], "a.ts");
        assert_eq!(catalog_ids(&store, 10), ["a1", "a2", "b1"]);
        store.delete_file_rows("a.ts").expect("delete");
        write_nodes(&store, &[node("a2", "Beta", "a.ts", 5)], "a.ts");
        assert_eq!(catalog_ids(&store, 10), ["b1", "a2"]);
    }

    #[test]
    fn zit_an_empty_store_has_an_empty_catalog() {
        let (_dir, store) = crate::database::test_store::writer("catalog-empty");
        assert!(store.node_catalog_after(0, 10).expect("read").is_empty());
    }
}
