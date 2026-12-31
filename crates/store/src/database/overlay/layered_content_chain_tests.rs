// codechi:test zit
mod integration {
    use super::super::content_chain::ContentChain;
    use crate::database::test_store::{file, seeded};
    use crate::{FileWrites, LayerId, LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn layered_content_chain_is_top_first_and_checks_the_middle_pin() {
        let (dir, base) = seeded("layered-content-chain");
        let path = base.path().to_owned();
        let revision = base.content_revision().unwrap();
        let middle_path = dir.join("middle.db");
        let middle = LayeredStore::create(&middle_path, Box::new(base)).unwrap();
        for name in ["first.ts", "second.ts"] {
            middle.write_batch(&StoreBatch {
                files: &[file(name, "new")],
                ..Default::default()
            }).unwrap();
        }
        let mid = middle.overlay.content_revision().unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        assert_eq!(top.content_chain().unwrap(), [top.overlay.content_revision().unwrap(), mid, revision]);
        Store::open_writer(&path).unwrap().write_batch(&StoreBatch {
            files: &[file("changed.ts", "new")],
            ..Default::default()
        }).unwrap();
        assert!(matches!(top.content_chain(), Err(StoreError::StaleLayer { layer, .. })
            if layer == LayerId::new(&middle_path)));
    }
}
