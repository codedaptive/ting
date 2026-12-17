// codechi:test zit
//! `Store::nodes_by_qualified_name`: exact.

mod integration {
    use crate::database::test_store::seeded;

    #[test]
    fn zit_finds_the_node_with_that_qualified_name() {
        let (_dir, store) = seeded("nodes-by-qname");
        let ids: Vec<String> = store
            .nodes_by_qualified_name("b.ts::alpha")
            .expect("read")
            .into_iter()
            .map(|n| n.id)
            .collect();
        assert_eq!(ids, ["b1"]);
    }
}
