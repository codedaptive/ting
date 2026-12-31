// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use crate::database::test_store::seeded;
    use crate::database::writes::upsert_metadata::upsert_metadata;
    use crate::LayeredStore;

    #[test]
    fn layer_transaction_touching_reports_only_work_tables() {
        let (dir, base) = seeded("transaction-touching");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        for (keys, expected) in [
            (vec!["one", "two"], BTreeSet::from(["project_metadata".to_owned()])),
            (vec![], BTreeSet::new()),
        ] {
            let (_, tables) = layer.layer_transaction_touching(|rows| {
                keys.iter().try_for_each(|key| upsert_metadata(rows, key, "v", 1))
            }).unwrap();
            assert_eq!(tables, expected, "{keys:?}");
        }
    }
}
