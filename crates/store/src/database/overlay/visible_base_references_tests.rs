// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use super::super::visible_base_references::visible_base_references;
    use crate::database::test_store::{reference, writer};
    use crate::{LayeredStore, ReferenceKey, StoreBatch};

    #[test]
    fn zit_hidden_and_overridden_keys_have_no_visible_rows() {
        let f = fixture("visible-base-references");
        let shadow = f.layer.shadowed_reads().unwrap();
        let rows = |from: &str, name: &str, file: &str| {
            let key = ReferenceKey::from(&reference(from, name, file));
            visible_base_references(&*f.layer.base, &shadow, &key).unwrap()
        };
        assert_eq!(rows("b2", "keep", "b.ts").len(), 1);
        assert!(rows("b1", "replace", "b.ts").is_empty());
        assert!(rows("old-a", "hidden", "a.ts").is_empty());
        assert!(rows("b2", "other", "b.ts").is_empty());
    }

    #[test]
    fn zit_every_identical_duplicate_of_the_key_is_answered() {
        let (dir, base) = writer("visible-base-reference-duplicates");
        let twin = reference("a", "util.get", "a.ts");
        let mut sibling = twin.clone();
        sibling.line = 9;
        base.write_batch(&StoreBatch { references: &[twin.clone(), twin.clone(), sibling], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let shadow = layer.shadowed_reads().unwrap();
        let found = visible_base_references(&*layer.base, &shadow, &ReferenceKey::from(&twin)).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found[0].row_id < found[1].row_id);
    }
}
