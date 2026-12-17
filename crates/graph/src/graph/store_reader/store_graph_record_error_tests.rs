// codechi:test rit
use super::test_index::TestIndex;
use ::store::StoreError;

#[test]
fn records_only_the_first_failure_and_taking_frees_the_slot() {
    let index = TestIndex::new("record-error", &[], &[], &[]);
    index.graph.record_error(StoreError::ReadOnly);
    index.graph.record_error(StoreError::NoIndex {
        path: index.folder().join("missing"),
    });
    assert!(matches!(
        index.graph.take_error(),
        Some(StoreError::ReadOnly)
    ));
    assert!(index.graph.take_error().is_none());
    index.graph.record_error(StoreError::NoIndex {
        path: index.folder().join("missing"),
    });
    assert!(matches!(
        index.graph.take_error(),
        Some(StoreError::NoIndex { .. })
    ));
}
