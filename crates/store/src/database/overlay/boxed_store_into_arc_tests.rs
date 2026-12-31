// codechi:test zit
mod integration {
    use std::sync::Arc;

    use super::super::overlay_base::OverlayBase;
    use crate::database::test_store::writer;

    #[test]
    fn zit_boxed_store_keeps_depth_in_arc() {
        let (_dir, store) = writer("boxed-store-into-arc");
        let base: Arc<dyn OverlayBase> = Box::new(store).into();
        assert_eq!(base.layer_depth(), 0);
    }
}
