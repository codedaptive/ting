// codechi:test zit
use super::search_test_support::store_with;
use super::store_nodes::store_nodes;
use super::store_nodes_with::store_nodes_with;

mod integration {
    use super::*;

    #[test]
    fn zit_store_nodes_with_reports_each_file_read_once_and_returns_store_nodes() {
        let three = [("b.rs", "pub fn b() {}\n"), ("a.rs", "pub fn a() {}\n"), ("c.rs", "pub fn c() {}\n")];
        let rows: [(&str, &[(&str, &str)], usize); 2] = [("three files", &three, 3), ("empty", &[], 0)];
        for (row, files, expected_reads) in rows {
            let (_dir, store) = store_with("store-nodes-with", files);
            let mut reads = 0;
            let nodes = store_nodes_with(&store, &mut || reads += 1).unwrap();
            assert_eq!(reads, expected_reads, "{row}");
            assert_eq!(nodes, store_nodes(&store).unwrap(), "{row}");
        }
    }
}
