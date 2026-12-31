// codechi:test zit
//! `LayeredStore::copied_in` checks the pin and reads only the overlay's mark.

mod integration {
    use crate::database::test_store::{file, writer};
    use crate::{LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_layered_copied_in() {
        for (case, base_mark, overlay_mark, pin, expected) in [
            ("neither", false, false, "current", Some(false)),
            ("base only", true, false, "current", Some(false)),
            ("overlay only", false, true, "current", Some(true)),
            ("stale", false, true, "stale", None),
            ("unpinned", false, false, "none", None),
        ] {
            let (dir, base) = writer(case);
            if base_mark { base.mark_copied_in(1).unwrap(); }
            let path = base.path().to_path_buf();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            if overlay_mark { layer.overlay.mark_copied_in(2).unwrap(); }
            if pin == "stale" {
                Store::open_writer(&path).unwrap().write_batch(&StoreBatch {
                    files: &[file("moved.ts", "v1")], ..Default::default()
                }).unwrap();
            } else if pin == "none" { layer.clear_overlay_removing(&[]).unwrap(); }
            match expected {
                Some(expected) => assert_eq!(layer.copied_in().unwrap(), expected, "{case}"),
                None => assert!(matches!(layer.copied_in(), Err(StoreError::StaleLayer { .. })), "{case}"),
            }
        }
    }
}
