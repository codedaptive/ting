// codechi:test rit
//! `StoreGraph::settle`: a failed read gives the neutral value and keeps the first error for `take_error`.

use ::store::StoreError;

use super::test_index::TestIndex;

#[test]
fn a_success_passes_through_and_records_nothing() {
    let index = TestIndex::new("settle-ok", &[], &[], &[]);
    assert_eq!(index.graph.settle(Ok(vec![1, 2]), Vec::new()), vec![1, 2]);
    assert!(index.graph.take_error().is_none());
}

#[test]
fn a_failure_gives_the_neutral_value_and_the_first_error_is_kept() {
    let index = TestIndex::new("settle-err", &[], &[], &[]);
    let first: Result<usize, StoreError> = Err(StoreError::ReadOnly);
    assert_eq!(index.graph.settle(first, 0), 0);
    let missing = StoreError::NoIndex {
        path: "later".into(),
    };
    assert!(!index.graph.settle(Err(missing), false));
    assert!(matches!(
        index.graph.take_error(),
        Some(StoreError::ReadOnly)
    ));
    assert!(index.graph.take_error().is_none());
}
