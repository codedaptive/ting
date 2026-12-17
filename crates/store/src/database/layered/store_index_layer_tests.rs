// codechi:test zit
mod integration {
    use crate::database::test_store::{seeded, writer};
    use crate::{IndexLayer, Store};

    #[test]
    fn zit_layer_identity_is_the_database_path() {
        let (_dir, store) = seeded("layer-identity");
        assert_eq!(<Store as IndexLayer>::layer_id(&store).path(), store.path());
    }

    #[test]
    fn zit_revision_reads_the_revision_counter() {
        let (_dir, store) = seeded("layer-revision");
        store.set_metadata("revision", "42", 1).unwrap();
        store.set_metadata("content_revision", "17", 1).unwrap();
        assert_eq!(<Store as IndexLayer>::revision(&store).unwrap(), 42);
        let (_empty_dir, empty) = writer("layer-revision-empty");
        assert_eq!(<Store as IndexLayer>::revision(&empty).unwrap(), 0);
    }

    #[test]
    fn zit_content_revision_reads_the_content_counter() {
        let (_dir, store) = seeded("layer-content-revision");
        store.set_metadata("revision", "42", 1).unwrap();
        store.set_metadata("content_revision", "17", 1).unwrap();
        assert_eq!(<Store as IndexLayer>::content_revision(&store).unwrap(), 17);
        let (_empty_dir, empty) = writer("layer-content-empty");
        assert_eq!(<Store as IndexLayer>::content_revision(&empty).unwrap(), 0);
    }

    #[test]
    fn zit_last_indexed_at_reads_the_latest_file_timestamp() {
        let (_dir, store) = seeded("layer-last-indexed");
        assert_eq!(<Store as IndexLayer>::last_indexed_at(&store).unwrap(), Some(2));
        let (_empty_dir, empty) = writer("layer-last-indexed-empty");
        assert_eq!(<Store as IndexLayer>::last_indexed_at(&empty).unwrap(), None);
    }
}
