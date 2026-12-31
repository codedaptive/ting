// codechi:test rit
//! Taking a buffered synthesis read error (fork 4fdda779, callback-synthesizer.ts).

use super::StoreSynthesisGraph;
use ::resolve_base::test_support::TempStore;
use ::shared::Node;
use ::store::StoreError;

#[test]
#[ignore = "wider than a unit test: opens a real store on disk"]
fn taking_an_error_clears_it_without_affecting_later_reads() {
    let temp = TempStore::new("synthesis-store-take-error");
    let graph = StoreSynthesisGraph::new(&temp.store);
    assert!(graph.keep::<Vec<Node>>(Err(StoreError::ReadOnly)).is_empty());
    assert!(matches!(graph.take_error(), Some(StoreError::ReadOnly)));
    assert!(graph.take_error().is_none());
    assert_eq!(graph.keep(Ok(vec![1])), vec![1]);
    assert!(graph.take_error().is_none());
}
