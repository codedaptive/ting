// codechi:test zit
//! `Store::nodes_by_lower_name`: ASCII case is ignored on both sides.

mod integration {
    use crate::database::test_store::seeded;

    #[test]
    fn zit_ignores_ascii_case_of_the_query_and_the_name() {
        let (_dir, store) = seeded("nodes-by-lower");
        let ids: Vec<String> = store
            .nodes_by_lower_name("BETA")
            .expect("read")
            .into_iter()
            .map(|n| n.id)
            .collect();
        assert_eq!(ids, ["a2"]);
    }
}
