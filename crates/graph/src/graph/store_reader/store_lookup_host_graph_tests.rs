// codechi:test rit
//! `StoreLookupHost::graph`: the graph reader the host reads through.

use ::shared::NodeKind;
use crate::graph::reader::GraphReader;
use crate::graph::test_support::t_node;
use ::search::search::rank::SearchOptions;

use super::store_lookup_host::StoreLookupHost;
use super::test_index::TestIndex;

#[test]
fn rit_reads_the_same_index() {
    let index = TestIndex::new("host-graph", &[t_node("A", NodeKind::Function)], &[], &[]);
    let host = StoreLookupHost::open(&index.folder().join(::store::location::DATABASE_FILENAME), SearchOptions::default())
        .unwrap();
    assert_eq!(host.graph().node_count(), 1);
}
