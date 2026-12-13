//! Chunked writes and duplicate counts (fork 4fdda779, callback-synthesizer.ts:5712-5719).

use ::resolve_synthesis::write_synthesized_edges;
use ::resolve_base::test_support::TempStore;
use ::shared_model::{Edge, EdgeKind, Provenance};

fn edge(line: u32) -> Edge {
    Edge {
        source: "dispatch".into(),
        target: "callback".into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: Some(line),
        column: None,
        provenance: Some(Provenance::Heuristic),
    }
}

pub(crate) mod integration {
    use super::*;

    pub(crate) const CASES: &[crate::Case] = &[
        ("rit_writing_empty_edges_returns_zero_and_stores_nothing", || {
            let temp = TempStore::new("synthesis-write-empty");
            assert_eq!(write_synthesized_edges(&temp.store, &[], &[]).unwrap(), 0);
            assert!(temp.store.edges_out("dispatch", &[]).unwrap().is_empty());
        }),
        ("rit_duplicate_edges_count_twice_but_are_stored_once", || {
            let temp = TempStore::new("synthesis-write-duplicates");
            assert_eq!(
                write_synthesized_edges(&temp.store, &[edge(1), edge(1)], &[]).unwrap(),
                2
            );
            assert_eq!(
                temp.store.edges_out("dispatch", &[]).unwrap(),
                vec![edge(1)]
            );
        }),
        ("rit_a_second_chunk_is_written_and_its_duplicate_still_counts", || {
            let temp = TempStore::new("synthesis-write-chunks");
            let mut edges: Vec<Edge> = (1..=2001).map(edge).collect();
            edges.push(edge(1));
            assert_eq!(
                write_synthesized_edges(&temp.store, &edges, &[]).unwrap(),
                2002
            );
            assert_eq!(
                temp.store.edges_out("dispatch", &[]).unwrap(),
                edges[..2001]
            );
        }),
    ];
}
