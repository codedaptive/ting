// codechi:test zit
mod integration {
    use super::super::layered_row_ids::LayeredRowIds;
    use super::super::layered_row_ids_fixture_tests::DEPTH_ONE;
    use crate::database::test_store::{file, node, writer};
    use crate::{FileWrites, LayeredStore, Store, StoreBatch};

    fn sorted(mut rows: Vec<(i64, String)>) -> Vec<(i64, String)> {
        rows.sort();
        rows
    }

    /// A base of `p` (p.ts), `q` (q.ts) and `h` (h.ts), node rows 1-3; then h.ts deleted, `q` written again under its
    /// id with a new name (no file record, so the overlay replaces the base row) and a new node `r`. One index keeps
    /// `q` at row 2 and numbers `r` 3; the stack keeps the base ids 1 and 2, drops `h`, and numbers `r` as the overlay's
    /// second node row, `(1 << 40) | 2`. Both put the rows in the order p, q, r.
    #[test]
    fn zit_node_row_ids_keep_replaced_base_rows_and_number_new_rows_above_the_base() {
        let (dir, base) = writer("merged-node-row-ids");
        let plain = Store::open_writer(&dir.join("plain.db")).unwrap();
        let nodes = [node("p", "p", "p.ts", 1), node("q", "q", "q.ts", 1), node("h", "h", "h.ts", 1)];
        let files = [file("p.ts", "p"), file("q.ts", "q"), file("h.ts", "h")];
        let base_batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
        base.write_batch(&base_batch).unwrap();
        plain.write_batch(&base_batch).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let changed = [node("q", "renamed", "q.ts", 4), node("r", "r", "r.ts", 1)];
        let change_batch = StoreBatch { nodes: &changed, ..Default::default() };
        FileWrites::delete_file_rows(&layer, "h.ts").unwrap();
        FileWrites::write_batch(&layer, &change_batch).unwrap();
        plain.delete_file_rows("h.ts").unwrap();
        plain.write_batch(&change_batch).unwrap();
        let ids = ["p", "q", "h", "r", "none"];
        assert_eq!(sorted(plain.node_row_ids(&ids).unwrap()), [(1, "p".to_owned()), (2, "q".into()), (3, "r".into())]);
        assert_eq!(sorted(layer.node_row_ids(&ids).unwrap()), [(1, "p".to_owned()), (2, "q".into()), (DEPTH_ONE + 2, "r".into())]);
        assert_eq!(sorted(layer.node_row_ids(&["q"]).unwrap()), [(2, "q".to_owned())]);
    }
}
