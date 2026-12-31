// codechi:test zit
//! `Store::node_catalog_of_file`: one file's nodes in row order, not line order.

mod integration {
    use crate::database::test_store::file;
    use crate::database::test_store::node;
    use crate::database::test_store::seeded;
    use crate::database::StoreBatch;

    #[test]
    fn zit_reads_the_files_nodes_in_row_order() {
        let (_dir, store) = seeded("file-catalog");
        // Stored after a1 and a2 but on an earlier line: row order puts it last, line order would not.
        let nodes = [node("a0", "zero", "a.ts", 0)];
        let files = [file("a.ts", "h2")];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                files: &files,
                ..StoreBatch::default()
            })
            .expect("write");
        let rows = store.node_catalog_of_file("a.ts").expect("read");
        let names: Vec<(&str, &str)> = rows
            .iter()
            .map(|n| (n.id.as_str(), n.name.as_str()))
            .collect();
        assert_eq!(names, [("a1", "alpha"), ("a2", "Beta"), ("a0", "zero")]);
        assert!(rows.windows(2).all(|w| w[0].row_id < w[1].row_id));
    }

    #[test]
    fn zit_a_path_with_no_nodes_reads_nothing() {
        let (_dir, store) = seeded("file-catalog-none");
        assert!(store.node_catalog_of_file("z.ts").expect("read").is_empty());
    }
}
