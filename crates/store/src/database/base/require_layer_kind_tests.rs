// codechi:test zit
//! `require_layer_kind`: an index open refuses an overlay, an overlay open refuses anything else.

use std::path::Path;

use crate::database::base::require_layer_kind::require_layer_kind;
use crate::database::StoreError;

#[test]
fn a_file_with_no_store_is_an_index() {
    let path = Path::new("/p/new.db");
    assert!(require_layer_kind(None, path, false).is_ok());
    assert!(matches!(require_layer_kind(None, path, true),
        Err(StoreError::NotAnOverlay { path: p }) if p == path));
}

mod integration {
    use crate::database::base::require_layer_kind::require_layer_kind;
    use crate::database::test_store::writer;
    use crate::database::StoreError;
    use crate::schema::{LAYER_KIND_INDEX, LAYER_KIND_KEY, LAYER_KIND_OVERLAY};

    #[test]
    fn zit_absent_and_index_kinds_are_indexes() {
        let (_dir, store) = writer("layer-kind-index");
        let path = store.path().to_path_buf();
        for kind in [None, Some(LAYER_KIND_INDEX)] {
            if let Some(kind) = kind {
                store.set_metadata(LAYER_KIND_KEY, kind, 1).unwrap();
            }
            assert!(require_layer_kind(Some(store.rows().as_ref()), &path, false).is_ok());
            assert!(matches!(require_layer_kind(Some(store.rows().as_ref()), &path, true),
                Err(StoreError::NotAnOverlay { path: p }) if p == path));
        }
    }

    #[test]
    fn zit_the_overlay_kind_is_an_overlay() {
        let (_dir, store) = writer("layer-kind-overlay");
        let path = store.path().to_path_buf();
        store.set_metadata(LAYER_KIND_KEY, LAYER_KIND_OVERLAY, 1).unwrap();
        assert!(require_layer_kind(Some(store.rows().as_ref()), &path, true).is_ok());
        assert!(matches!(require_layer_kind(Some(store.rows().as_ref()), &path, false),
            Err(StoreError::OverlayNeedsBase { path: p }) if p == path));
    }
}
