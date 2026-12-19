// codechi:test zit
mod integration {
    use std::sync::Arc;

    use crate::database::test_store::writer;

    #[test]
    fn zit_reuses_the_revision_cache_until_reconnect() {
        let (_dir, store) = writer("synth-touch-reconnect");
        let first = store.synth_touch_cache().unwrap();
        assert!(Arc::ptr_eq(&first, &store.synth_touch_cache().unwrap()));
        store.reconnect().unwrap();
        assert!(store.synth_touch_memo.lock().unwrap().is_none());
    }
}
