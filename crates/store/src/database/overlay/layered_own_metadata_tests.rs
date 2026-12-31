// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use crate::{LayeredStore, SyncReads};

    #[test]
    fn zit_own_metadata_reads_only_the_overlay() {
        let mut failures = Vec::new();
        for (key, overlay, own, merged) in [
            ("base-only", None, None, Some("base value")),
            ("both", Some("overlay value"), Some("overlay value"), Some("overlay value")),
        ] {
            let result = std::panic::catch_unwind(|| {
                let (dir, base) = writer("own-metadata");
                base.set_metadata(key, "base value", 1).unwrap();
                let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
                if let Some(value) = overlay {
                    layer.overlay.set_metadata(key, value, 1).unwrap();
                }
                assert_eq!(layer.own_metadata(key).unwrap().as_deref(), own, "{key}");
                assert_eq!(layer.metadata(key).unwrap().as_deref(), merged, "{key}");
            });
            if result.is_err() { failures.push(key); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
