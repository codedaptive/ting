// codechi:test zit
//! `Store::nodes_by_file`: a file's nodes by start line.

mod integration {
    use crate::database::test_store::seeded;

    #[test]
    fn zit_lists_the_files_nodes_by_line() {
        let (_dir, store) = seeded("nodes-by-file");
        let ids: Vec<String> = store
            .nodes_by_file("a.ts")
            .expect("read")
            .into_iter()
            .map(|n| n.id)
            .collect();
        assert_eq!(ids, ["a1", "a2"]);
    }
}
