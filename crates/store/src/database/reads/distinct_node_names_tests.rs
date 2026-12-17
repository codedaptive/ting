// codechi:test zit
//! `Store::distinct_node_names`: distinct names in ascending byte order.

mod integration {
    use crate::database::test_store::{seeded, writer};

    #[test]
    fn zit_returns_distinct_node_names_in_byte_order() {
        for (label, (_dir, store), expected) in [
            ("seeded", seeded("distinct-node-names"), vec!["Beta", "alpha"]),
            ("empty", writer("distinct-node-names-empty"), vec![]),
        ] {
            assert_eq!(store.distinct_node_names().expect("read"), expected, "{label}");
        }
    }
}
