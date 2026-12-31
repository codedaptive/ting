// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use shared::UnresolvedReference;

    use crate::database::test_store::{reference, writer};
    use crate::layer_file::{LayerFileReads, OverrideCause, ReferenceOverride};
    use crate::{HideCauses, LayeredStore, ReferenceKey, ReferenceWrites, Store, StoreBatch};

    fn insert(store: &Store, refs: &[UnresolvedReference]) {
        store.write_batch(&StoreBatch { references: refs, ..Default::default() }).unwrap();
    }

    #[test]
    fn retry_adds_only_the_names_of_requeued_copies() {
        let module = "lazy-import:pages/Item.ts";
        for (reference_name, names, ceiling, changed, expected) in [
            ("util.get", vec!["get", "other"], 1, 1, vec!["initial", "get"]),
            (module, vec![module, "ts"], 1, 1, vec!["initial", module, "ts"]),
            ("util.get", vec!["get"], 0, 0, vec!["initial"]),
            ("util.get", vec![], 1, 0, vec!["initial"]),
        ] {
            let (dir, base) = writer("retry-hidden-copy");
            let value = reference("a", reference_name, "a.ts");
            insert(&base, std::slice::from_ref(&value));
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let key = ReferenceKey::from(&value);
            let initial = BTreeSet::from([OverrideCause::Name("initial".into())]);
            layer.park_references_by_key(std::slice::from_ref(&key), &HideCauses::from([(key.clone(), initial)])).unwrap();
            let count = layer.requeue_retryable_parked_references(&names, ceiling, ceiling).unwrap();
            assert_eq!(count, changed, "{names:?} {ceiling}");
            let causes = expected.into_iter().map(|name| OverrideCause::Name(name.into())).collect();
            assert_eq!(layer.reference_overrides().unwrap(), [ReferenceOverride { hidden: key, causes }], "{names:?} {ceiling}");
        }
    }
}
