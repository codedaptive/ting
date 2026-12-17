// codechi:test zit
//! `Store::edges_out`: by source, filtered by kind, in the fork's order.

mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::seeded;

    #[test]
    fn zit_lists_outgoing_edges_by_kind_then_target() {
        let (_dir, store) = seeded("edges-out");
        let all: Vec<(EdgeKind, String)> = store
            .edges_out("a2", &[])
            .expect("read")
            .into_iter()
            .map(|e| (e.kind, e.target))
            .collect();
        assert_eq!(
            all,
            [
                (EdgeKind::Calls, "b1".into()),
                (EdgeKind::References, "a1".into())
            ]
        );
        assert_eq!(
            store
                .edges_out("a2", &[EdgeKind::References])
                .expect("read")
                .len(),
            1
        );
    }
}
