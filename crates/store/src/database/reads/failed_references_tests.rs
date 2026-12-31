// codechi:test zit
mod integration {
    use crate::database::test_store::{node, reference, writer};
    use crate::{HideCauses, ReferenceKey, StoreBatch};

    #[test]
    fn zit_failed_references_include_missing_sources_in_id_order() {
        let (_dir, store) = writer("failed-references");
        let refs = [
            reference("a", "zeta", "a.ts"),
            reference("a", "pending", "a.ts"),
            reference("missing", "alpha", "missing.ts"),
        ];
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "aye", "a.ts", 1)],
            references: &refs,
            ..Default::default()
        }).unwrap();
        for (index, expected) in [(2, vec![(3, "alpha")]), (0, vec![(1, "zeta"), (3, "alpha")])] {
            store.park_references_by_key(&[ReferenceKey::from(&refs[index])], &HideCauses::new()).unwrap();
            let rows = store.failed_references().unwrap();
            assert_eq!(
                rows.iter().map(|r| (r.row_id.unwrap(), r.reference_name.as_str())).collect::<Vec<_>>(),
                expected,
                "parked index {index}",
            );
        }
    }
}
