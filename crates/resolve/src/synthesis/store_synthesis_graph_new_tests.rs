// codechi:test rit
//! Fresh synthesis graph construction (fork 4fdda779, callback-synthesizer.ts).

use super::StoreSynthesisGraph;
use ::resolve_base::test_support::TempStore;

#[test]
fn a_new_graph_has_no_read_error() {
    let temp = TempStore::new("synthesis-store-new");
    assert!(StoreSynthesisGraph::new(&temp.store).take_error().is_none());
}
