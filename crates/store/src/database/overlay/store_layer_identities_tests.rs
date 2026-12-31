// codechi:test zit
mod integration {
    use super::super::layer_identities::LayerIdentities;
    use crate::database::test_store::{file, seeded};
    use crate::layer_file::LayerIdentity;
    use crate::{LayeredStore, StoreBatch};

    #[test]
    fn store_identities_follow_plain_and_layer_handle_revisions() {
        let (dir, base) = seeded("store-identities");
        let mut base_identity = LayerIdentity { recorded: None, content_revision: base.content_revision().unwrap() };
        assert_eq!(base.layer_identities().unwrap(), [base_identity.clone()]);
        base.write_batch(&StoreBatch { files: &[file("changed.ts", "new")], ..Default::default() }).unwrap();
        let revision = base.content_revision().unwrap();
        assert_ne!(base_identity.content_revision, revision);
        base_identity.content_revision = revision;
        assert_eq!(base.layer_identities().unwrap(), [base_identity.clone()]);
        let layer = LayeredStore::create(&dir.join("layer.db"), Box::new(base)).unwrap();
        let own = LayerIdentity { recorded: None, content_revision: layer.overlay.content_revision().unwrap() };
        assert_eq!(layer.into_store().layer_identities().unwrap(), [own, base_identity]);
    }
}
