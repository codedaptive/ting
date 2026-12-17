use super::fixtures::{node, reference};
use crate::{snapshot, stale_layer_states, FileWrites, MetadataWrites, ProjectGraph, ReferenceWrites};
use graph_data::{GraphError, IndexCompletion, ReferenceKey, StoreBatch};
use graph_data::status::*;
use graph_data::{StateRead, STATE_READ_TRIES};

/// An empty writer, then a completed job, copied-in mark and interrupted job.
pub fn index_status<G: ProjectGraph + MetadataWrites + FileWrites>(g: &G) {
    assert_eq!(g.completion().unwrap(), IndexCompletion::Unrecorded);
    assert!(!g.copied_in().unwrap());
    assert!(stale_layer_states(g).is_none());
    g.write_batch(&StoreBatch { nodes: &[node("a", "A", "a.rs")], ..Default::default() }).unwrap();
    assert!(g.db_size_bytes() > 0);
    assert!(g.wal_size_bytes() > 0);
    g.set_metadata(WRITE_COUNT_KEY, "7", 1).unwrap();
    assert_eq!(g.completion().unwrap(), IndexCompletion::Complete);
    g.set_metadata(COPIED_IN_KEY, "0", 2).unwrap();
    g.set_metadata(INDEXED_AT_COMMIT_KEY, "rev", 3).unwrap();
    assert!(g.copied_in().unwrap());
    g.set_metadata(INDEX_INCOMPLETE_KEY, "4", 4).unwrap();
    assert_eq!(g.completion().unwrap(), IndexCompletion::Incomplete);
    let stamps = g.layer_stamps().unwrap();
    let (_, state, copied) = &stamps[0];
    assert_eq!(state.recorded_revision.as_deref(), Some("rev"));
    assert_eq!(state.writes, 7);
    assert_eq!(state.completion, IndexCompletion::Incomplete);
    assert!(*copied);
}

/// Pending rows and rows without a live source are excluded. A tail need not match the whole name.
pub fn paired_reads<G: ProjectGraph + FileWrites + ReferenceWrites>(g: &G) {
    let source = node("a", "A", "a.rs");
    let mut orphan = reference("pkg.run");
    orphan.from_node_id = "missing".into();
    let refs = [reference("z.run"), reference("pkg.run"), orphan];
    g.write_batch(&StoreBatch { nodes: &[source.clone()], references: &refs, ..Default::default() }).unwrap();
    assert!(g.failed_references_with_full_name(&["pkg.run"]).unwrap().is_empty());
    g.park_references_by_key(&refs.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
    assert!(g.failed_references_with_full_name(&[]).unwrap().is_empty());
    assert!(g.failed_references_with_full_name(&["run"]).unwrap().is_empty());
    assert_eq!(g.failed_references_named(&["run"]).unwrap().len(), 2);
    let hits = g.failed_references_with_full_name(&["z.run", "pkg.run", "pkg.run"]).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].0.reference_name, "pkg.run");
    assert_eq!(hits[1].0.reference_name, "z.run");
    assert!(hits.iter().all(|(r, n)| n == &source && r.row_id.is_some()));
}

/// Retry a failed attempt after a metadata change. Stop after the fixed budget or a stamp error.
pub fn snapshots<G: ProjectGraph + MetadataWrites + FileWrites>(g: &G) {
    let mut attempts = 0;
    let answer = snapshot(g, || {
        attempts += 1;
        if attempts == 1 {
            g.set_metadata(COPIED_IN_KEY, "1", 1)?;
            return Err(GraphError::ReadOnly);
        }
        Ok(attempts)
    }).unwrap();
    assert!(matches!(answer, StateRead::Read { value: 2, .. }));
    assert_eq!(snapshot(g, || Err::<(), _>(GraphError::ReadOnly)), Err(GraphError::ReadOnly));
    attempts = 0;
    let answer = snapshot(g, || {
        attempts += 1;
        g.write_batch(&StoreBatch::default())
    }).unwrap();
    assert_eq!(attempts, STATE_READ_TRIES);
    assert!(matches!(answer, StateRead::Unsettled { states } if states[0].layer == g.layer_id()));
    g.set_metadata(WRITE_COUNT_KEY, "bad", 2).unwrap();
    assert!(g.completion().is_err());
    assert!(snapshot(g, || -> Result<(), GraphError> { panic!("read after failed stamp") }).is_err());
}

/// Raw stamps remain available after the pinned base changes.
pub fn stale_stack(g: &dyn ProjectGraph, advance: impl FnOnce()) {
    assert!(stale_layer_states(g).is_none());
    advance();
    let (layer, states) = stale_layer_states(g).unwrap();
    assert_eq!(layer, g.layer_id());
    assert_eq!(states.len(), 2);
    assert_eq!(states[0].layer, layer);
    assert_ne!(states[1].layer, layer);
}
