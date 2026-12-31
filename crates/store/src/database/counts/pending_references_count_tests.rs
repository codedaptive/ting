mod integration {
    use crate::database::test_store::{reference, seeded};
    use crate::ReferenceKey;
    use crate::HideCauses;

    #[test]
    fn zit_pending_references_count_excludes_parked_rows() {
        let (_dir, store) = seeded("pending-count");
        let key = ReferenceKey::from(&reference("a1", "store.get", "a.ts"));
        for (keys, expected) in [(&[][..], 1), (std::slice::from_ref(&key), 0)] {
            store.park_references_by_key(keys, &HideCauses::new()).unwrap();
            let pending = store.pending_references_count().unwrap();
            assert_eq!(pending, expected);
            assert_eq!(pending, store.counts().unwrap().pending_references);
        }
    }
}
