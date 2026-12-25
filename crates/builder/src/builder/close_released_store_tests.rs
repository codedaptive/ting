// codechi:test rit
use std::sync::Arc;

use super::builder_test_support::{idle_shared, indexed_repo};
use super::close_released_store::close_released_store;
use super::store_close::StoreClose;
use ::store::location::database_path;
use ::store::Store;

mod integration {
    use super::*;

    #[test]
    fn rit_closes_the_store_only_when_its_last_handle_is_released() {
        // (case, a store taken out, a second handle kept alive, closed, the "still open elsewhere" line logged)
        for (case, open, second, closed, still_open) in
            [("none", false, false, true, false), ("sole", true, false, true, false), ("shared", true, true, false, true)]
        {
            let root = indexed_repo(&format!("close-released-store-repo-{case}"));
            let (shared, recorded) = idle_shared(&format!("close-released-store-{case}"));
            let key = root.to_string_lossy().into_owned();
            let store = open.then(|| Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
            let weak = store.as_ref().map(Arc::downgrade);
            let kept = if second { store.clone() } else { None };
            let want = if closed { StoreClose::Closed } else { StoreClose::StillOpen };
            assert_eq!(close_released_store(&shared, &key, store), want, "{case}");
            // The sole handle was closed and dropped; a second handle keeps the store alive.
            assert_eq!(weak.map(|w| w.upgrade().is_some()), open.then_some(second), "{case}");
            let line = format!("the index of {key} is still open elsewhere; it closes when that ends");
            assert_eq!(recorded.logs.all().contains(&line), still_open, "{case}");
            drop(kept);
        }
    }
}
