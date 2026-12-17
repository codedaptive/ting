// codechi:test zut
use super::chunk_out::ChunkOut;
use ::resolve_base::types::ResolutionStats;

#[test]
fn zut_default_has_empty_vectors_and_default_stats() {
    assert_eq!(
        ChunkOut::default(),
        ChunkOut {
            resolved: vec![],
            unresolved: vec![],
            edges: vec![],
            type_member_edges: vec![],
            stats: ResolutionStats::default(),
        }
    );
}

