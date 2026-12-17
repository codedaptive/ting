// codechi:test rit
use super::chunk_out::ChunkOut;
use super::merge_chunks::merge_chunks;
use ::resolve_base::types::{ResolutionStats, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{Edge, EdgeKind, Language, ReferenceKind};

fn unresolved(name: &str) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: name.into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 1,
        file_path: "file.rs".into(),
        language: Language::Rust,
        candidates: None,
        row_id: None,
        name_tail: None,
    }
}

fn resolved(name: &str) -> ResolvedRef {
    ResolvedRef::new(&unresolved(name), name, 1.0, ResolvedBy::ExactMatch)
}

fn edge(source: &str) -> Edge {
    Edge {
        source: source.into(),
        target: "target".into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

#[test]
fn zut_empty_input_returns_default() {
    assert_eq!(merge_chunks(vec![]), ChunkOut::default());
}

#[test]
fn zut_every_arrival_order_concatenates_each_field_by_index_and_sums_stats() {
    let chunks = [
        ChunkOut {
            resolved: vec![resolved("r0")],
            unresolved: vec![unresolved("u0")],
            edges: vec![edge("c0")],
            type_member_edges: vec![edge("t0")],
            stats: ResolutionStats { total: 3, resolved: 2, unresolved: 1, by_method: [("exact".into(), 2), ("import".into(), 1)].into_iter().collect() },
        },
        ChunkOut {
            resolved: vec![resolved("r1")],
            unresolved: vec![unresolved("u1")],
            edges: vec![edge("c1")],
            type_member_edges: vec![edge("t1")],
            stats: ResolutionStats { total: 5, resolved: 3, unresolved: 2, by_method: [("exact".into(), 3), ("fuzzy".into(), 4)].into_iter().collect() },
        },
        ChunkOut {
            resolved: vec![resolved("r2")],
            unresolved: vec![unresolved("u2")],
            edges: vec![edge("c2")],
            type_member_edges: vec![edge("t2")],
            stats: ResolutionStats { total: 7, resolved: 4, unresolved: 3, by_method: [("exact".into(), 5), ("import".into(), 6)].into_iter().collect() },
        },
    ];
    let expected = ChunkOut {
        resolved: vec![resolved("r0"), resolved("r1"), resolved("r2")],
        unresolved: vec![unresolved("u0"), unresolved("u1"), unresolved("u2")],
        edges: vec![edge("c0"), edge("c1"), edge("c2")],
        type_member_edges: vec![edge("t0"), edge("t1"), edge("t2")],
        stats: ResolutionStats {
            total: 15,
            resolved: 9,
            unresolved: 6,
            by_method: [("exact".into(), 10), ("import".into(), 7), ("fuzzy".into(), 4)].into_iter().collect(),
        },
    };
    for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let arrival = order.into_iter().map(|i| (i, chunks[i].clone())).collect();
        assert_eq!(merge_chunks(arrival), expected, "arrival order {order:?}");
    }
}
