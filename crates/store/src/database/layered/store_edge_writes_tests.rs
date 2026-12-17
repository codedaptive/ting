// codechi:test zit
mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::{edge, seeded, writer};
    use crate::{EdgeKey, EdgeWrites};

    #[test]
    fn zit_delete_edges_by_key_removes_only_the_selected_edge() {
        let (_dir, store) = seeded("layer-delete-edge-key");
        let writer: &dyn EdgeWrites = &store;
        let key = EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None));
        assert_eq!(writer.delete_edges_by_key(&[key]).unwrap(), 1);
        assert!(store.edges_out("b1", &[]).unwrap().is_empty());
        assert_eq!(store.counts().unwrap().edges, 3);
    }

    #[test]
    fn zit_max_edge_id_is_the_highest_stored_edge_id() {
        // `seeded` writes four edges into a fresh file, so their ids are 1 to 4, `a1 -> b1` first. With id 1 deleted the
        // highest id is still 4 while only three rows remain, so a row count would answer 3.
        let (_dir, store) = seeded("layer-max-edge-seeded");
        let writer: &dyn EdgeWrites = &store;
        let lowest = EdgeKey::from(&edge("a1", "b1", EdgeKind::Calls, Some(2)));
        assert_eq!(writer.delete_edges_by_key(&[lowest]).unwrap(), 1);
        assert_eq!(writer.max_edge_id().unwrap(), 4);
    }

    #[test]
    fn zit_max_edge_id_is_zero_on_an_empty_store() {
        let (_dir, store) = writer("layer-max-edge-empty");
        let writer: &dyn EdgeWrites = &store;
        assert_eq!(writer.max_edge_id().unwrap(), 0);
    }
}
