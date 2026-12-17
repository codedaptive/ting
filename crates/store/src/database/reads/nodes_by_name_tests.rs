// codechi:test zit
//! `Store::nodes_by_name`: exact and case-sensitive, ordered by file.

mod integration {
    use crate::database::test_store::seeded;

    #[test]
    fn zit_finds_every_node_of_the_name_in_file_order() {
        let (_dir, store) = seeded("nodes-by-name");
        let ids: Vec<String> = store
            .nodes_by_name("alpha")
            .expect("read")
            .into_iter()
            .map(|n| n.id)
            .collect();
        assert_eq!(ids, ["a1", "b1"]);
        assert!(store.nodes_by_name("Alpha").expect("read").is_empty());
    }
}
