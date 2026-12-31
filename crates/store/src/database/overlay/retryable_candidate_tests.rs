// codechi:test rit
mod integration {
    use std::collections::BTreeSet;

    use super::super::retryable_candidate::RetryableCandidate;
    use crate::database::test_store::{reference, writer};
    use crate::{HideCauses, ReferenceKey, StoreBatch};

    #[test]
    fn projected_candidate_preserves_key_and_both_tails() {
        let (_dir, store) = writer("projected-candidate");
        let mut row = reference("from", "lazy-import:pages/Item.ts", "s.ts");
        row.line = 31;
        row.column = 7;
        let key = ReferenceKey::from(&row);
        store.write_batch(&StoreBatch { references: &[row], ..Default::default() }).unwrap();
        store.park_references_by_key(std::slice::from_ref(&key), &HideCauses::new()).unwrap();
        assert_eq!(store.failed_retryable_candidates(&["ts"]).unwrap(), [RetryableCandidate {
            row_id: 1,
            key,
            name_tail: "module:Item".into(),
            member_tail: "ts".into(),
            module_parked: true,
            matched: BTreeSet::from(["ts".to_owned()]),
        }]);
    }
}
