// codechi:test zit
//! `LayeredStore::base_pin`: the stored pin, `None` without one, an error for text that is not a revision.

mod integration {
    use crate::database::test_store::writer;
    use crate::schema::BASE_CONTENT_REVISION_KEY;
    use crate::LayeredStore;

    #[test]
    fn zit_reads_the_stored_pin() {
        let (dir, base) = writer("base-pin-read");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.set_metadata(BASE_CONTENT_REVISION_KEY, "64", 1).unwrap();
        assert_eq!(layer.base_pin().unwrap(), Some(64));
    }

    #[test]
    fn zit_a_cleared_overlay_has_no_pin() {
        let (dir, base) = writer("base-pin-none");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.clear_overlay_removing(&[]).unwrap();
        assert_eq!(layer.base_pin().unwrap(), None);
    }

    #[test]
    fn zit_a_pin_that_is_not_a_number_is_an_error() {
        let (dir, base) = writer("base-pin-bad");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.set_metadata(BASE_CONTENT_REVISION_KEY, "soon", 1).unwrap();
        assert!(layer.base_pin().is_err());
    }
}
