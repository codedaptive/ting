// codechi:test zit
mod integration {
    use std::sync::Arc;

    use super::super::overlay_base::OverlayBase;
    use crate::database::test_store::writer;
    use crate::LayeredStore;

    #[test]
    fn zit_boxed_layered_store_keeps_depth_in_arc() {
        let (dir, store) = writer("boxed-layered-store-into-arc");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(store)).unwrap();
        let base: Arc<dyn OverlayBase> = Box::new(layer).into();
        assert_eq!(base.layer_depth(), 1);
    }
}
