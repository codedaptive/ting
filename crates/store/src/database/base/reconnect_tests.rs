// codechi:test zit
mod integration {
    use crate::database::test_store::{file, writer};
    use crate::{LayeredStore, Store, StoreBatch};

    #[test]
    fn reconnect_discards_the_overlay_shadow() {
        let (dir, base) = writer("reconnect-overlay-shadow");
        base.write_batch(&StoreBatch {
            files: &[file("base.ts", "base")],
            ..Default::default()
        })
        .unwrap();
        let reader = Store::open_reader(base.path()).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(reader))
            .unwrap()
            .into_store();
        let layer = handle.layer.as_ref().unwrap();
        let shadow = layer.shadowed_reads().unwrap();
        let key = layer.shadow_cache.key_of(&shadow).unwrap();
        handle.reconnect().unwrap();
        assert!(layer.shadow_cache.hit(&key).is_none());
    }
}
