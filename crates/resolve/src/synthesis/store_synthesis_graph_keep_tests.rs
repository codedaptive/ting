// codechi:test rit
//! Failed-read defaults and first-error retention (fork 4fdda779, callback-synthesizer.ts).

use std::path::PathBuf;

use super::StoreSynthesisGraph;
use ::resolve_base::test_support::TempStore;
use ::shared::{Edge, FileRecord, Node};
use ::store::StoreError;

#[test]
#[ignore = "wider than a unit test: opens a real store on disk"]
fn failed_reads_answer_empty_keep_the_first_error_and_reset_when_taken() {
    let temp = TempStore::new("synthesis-store-errors");
    let graph = StoreSynthesisGraph::new(&temp.store);
    assert!(graph
        .keep::<Vec<Node>>(Err(StoreError::InvalidPath {
            path: PathBuf::from("first")
        }))
        .is_empty());
    assert!(graph
        .keep::<Option<Node>>(Err(StoreError::ReadOnly))
        .is_none());
    assert!(graph
        .keep::<Vec<Edge>>(Err(StoreError::ReadOnly))
        .is_empty());
    assert!(graph
        .keep::<Vec<FileRecord>>(Err(StoreError::ReadOnly))
        .is_empty());
    assert_eq!(graph.keep(Ok(vec![1])), vec![1]);
    assert!(
        matches!(graph.take_error(), Some(StoreError::InvalidPath { path }) if path == PathBuf::from("first"))
    );
    assert!(graph.take_error().is_none());
    assert!(graph
        .keep::<Vec<Node>>(Err(StoreError::ReadOnly))
        .is_empty());
    assert!(matches!(graph.take_error(), Some(StoreError::ReadOnly)));
    assert!(graph.take_error().is_none());
}
