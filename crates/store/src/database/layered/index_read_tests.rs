// codechi:test zit
mod integration {
    use crate::database::test_store::{seeded, writer};
    use crate::IndexRead;

    fn node_count(layer: &dyn IndexRead) -> usize {
        layer.counts().unwrap().nodes
    }

    #[test]
    fn zit_store_is_usable_as_an_index_read_trait_object() {
        let (_dir, store) = seeded("layer-object");
        assert_eq!(node_count(&store), 3);
        let (_empty_dir, empty) = writer("layer-object-empty");
        assert_eq!(node_count(&empty), 0);
    }
}
