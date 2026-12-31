// codechi:test rit
use super::may_pipeline::may_pipeline;
use super::parallel_chunks::ChunkOut;
use ::shared::{Edge, EdgeKind};

fn edge(kind: EdgeKind) -> Edge {
    Edge { source: "source".into(), target: "target".into(), kind, metadata: None, line: None, column: None, provenance: None }
}

#[test]
fn prerequisites_never_pipeline() {
    assert!(!may_pipeline(false, &ChunkOut::default()));
    assert!(!may_pipeline(false, &ChunkOut { edges: vec![edge(EdgeKind::Calls)], ..ChunkOut::default() }));
}

#[test]
fn dependents_with_calls_may_pipeline() {
    assert!(may_pipeline(true, &ChunkOut { edges: vec![edge(EdgeKind::Calls)], ..ChunkOut::default() }));
}

#[test]
fn supertype_edges_in_either_output_list_prevent_pipelining() {
    for kind in [EdgeKind::Extends, EdgeKind::Implements] {
        assert!(!may_pipeline(true, &ChunkOut { edges: vec![edge(kind)], ..ChunkOut::default() }));
        assert!(!may_pipeline(true, &ChunkOut { type_member_edges: vec![edge(kind)], ..ChunkOut::default() }));
    }
}
