// codechi:test zit
//! `Store::edge_kind_counts`: only kinds with edges.

mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::seeded;

    #[test]
    fn zit_counts_the_kinds_present() {
        let (_dir, store) = seeded("edge-kind-counts");
        let counts = store.edge_kind_counts().expect("count");
        assert!(counts.contains(&(EdgeKind::Calls, 3)));
        assert!(counts.contains(&(EdgeKind::References, 1)));
        assert_eq!(counts.len(), 2);
    }
}
