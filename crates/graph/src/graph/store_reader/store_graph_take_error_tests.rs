// codechi:test rit
//! `StoreGraph::take_error`: nothing after clean reads; a recorded error is handed out once.

use ::store::StoreError;
use crate::graph::reader::GraphReader;

use super::test_index::TestIndex;

#[test]
fn rit_clean_reads_leave_no_error() {
    let index = TestIndex::new("take-clean", &[], &[], &[]);
    assert!(index.graph.node_by_id("A").is_none());
    assert!(index.graph.all_files().is_empty());
    assert!(index.graph.take_error().is_none());
}

#[test]
fn a_recorded_error_is_taken_once() {
    let index = TestIndex::new("take-once", &[], &[], &[]);
    index.graph.settle(Err::<(), _>(StoreError::ReadOnly), ());
    assert!(matches!(
        index.graph.take_error(),
        Some(StoreError::ReadOnly)
    ));
    assert!(index.graph.take_error().is_none());
}
