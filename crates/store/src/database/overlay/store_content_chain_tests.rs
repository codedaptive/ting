// codechi:test zit
mod integration {
    use super::super::content_chain::ContentChain;
    use crate::database::test_store::seeded;
    use crate::LayeredStore;

    #[test]
    fn store_content_chain_includes_the_base_of_a_layer_handle() {
        let (dir, base) = seeded("store-content-chain");
        let revision = base.content_revision().unwrap();
        assert_eq!(base.content_chain().unwrap(), [revision]);
        let layer = LayeredStore::create(&dir.join("layer.db"), Box::new(base)).unwrap();
        let own = layer.overlay.content_revision().unwrap();
        assert_eq!(layer.into_store().content_chain().unwrap(), [own, revision]);
    }
}
