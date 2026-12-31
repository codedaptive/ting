// codechi:test zit
//! `OverlayBase for Store`: a full index is depth 0, and an overlay over it is depth 1.

mod integration {
    use super::super::layer_depth::LayerDepth;
    use crate::database::test_store::writer;
    use crate::LayeredStore;

    #[test]
    fn zit_a_store_is_depth_zero() {
        let (_dir, store) = writer("store-depth");
        assert_eq!(store.layer_depth(), 0);
    }

    #[test]
    fn zit_an_overlay_over_a_store_is_depth_one() {
        let (dir, store) = writer("store-depth-overlay");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(store)).unwrap();
        assert_eq!(layer.depth, 1);
    }
}
