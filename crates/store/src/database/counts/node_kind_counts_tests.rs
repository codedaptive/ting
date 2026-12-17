// codechi:test zit
//! `Store::node_kind_counts`: only kinds with nodes.

mod integration {
    use ::shared::NodeKind;
    use crate::database::test_store::seeded;

    #[test]
    fn zit_counts_the_kinds_present() {
        let (_dir, store) = seeded("node-kind-counts");
        assert_eq!(
            store.node_kind_counts().expect("count"),
            [(NodeKind::Function, 3)]
        );
    }
}
