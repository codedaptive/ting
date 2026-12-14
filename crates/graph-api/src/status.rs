use super::*;
use store_types::{StateRead, STATE_READ_TRIES};

/// Read the status and storage use of the current index.
pub trait IndexStatusReads {
    /// Bytes occupied by the index, or zero when unavailable.
    fn db_size_bytes(&self) -> u64;
    /// Bytes of outstanding write-ahead log.
    fn wal_size_bytes(&self) -> u64;
    /// Whether the last job finished.
    fn completion(&self) -> Result<IndexCompletion, GraphError>;
    /// Whether a copied index still needs to catch up.
    fn copied_in(&self) -> Result<bool, GraphError>;
}

/// Read parked rows paired with their live source nodes, by tail or by exact name.
pub trait FailedReferenceReads: ReferenceReads {
    /// Match the whole name, ignoring repeated names and missing source nodes.
    fn failed_references_with_full_name(&self, names: &[&str])
        -> Result<Vec<(UnresolvedReference, Node)>, GraphError>;
}

/// Up to `STATE_READ_TRIES` times: read `stamps`, run `read`, read `stamps` again. Equal stamps mean no write
/// transaction committed and none of the four keys the stamps read (`LayerState`'s three and the copied-in mark)
/// changed while it read, so its outcome is
/// the answer: `StateRead::Read` with the stamps' layer states, or its error as it
/// is. Stamps that moved are tried again, an error included, since the commit may have caused it. When every try
/// moved: `StateRead::Unsettled` with the last stamps seen, which the caller answers as `cut-short`, naming
/// `STATE_READ_TRIES` (server spec rule 46; `incomplete-index` is for a build or sync that did not finish). PersistenceKit has no read snapshot, so this bracket
/// stands in for one; it takes no writer lock and writes nothing. An error reading the stamps is returned at once.
pub fn snapshot<T, E: From<GraphError>>(
    graph: &dyn LayerStamps,
    mut read: impl FnMut() -> Result<T, E>,
) -> Result<StateRead<T>, E> {
    let mut last = Vec::new();
    for _ in 0..STATE_READ_TRIES {
        let before = graph.layer_stamps()?;
        let outcome = read();
        let after = graph.layer_stamps()?;
        if before == after {
            return Ok(StateRead::Read { value: outcome?, states: layer_states(after) });
        }
        last = after;
    }
    Ok(StateRead::Unsettled { states: layer_states(last) })
}

fn layer_states(stamps: Vec<(u64, LayerState, bool)>) -> Vec<LayerState> {
    stamps.into_iter().map(|(_, state, _)| state).collect()
}

/// Return the mismatched layer and the raw stack, top first, even when its pin is stale.
pub fn stale_layer_states(graph: &dyn ProjectGraph) -> Option<(LayerId, Vec<LayerState>)> {
    let Err(GraphError::StaleLayer { layer, .. }) = graph.revision() else {
        return None;
    };
    let states = match snapshot(graph, || Ok::<_, GraphError>(())).ok()? {
        StateRead::Read { states, .. } | StateRead::Unsettled { states } => states,
    };
    Some((layer, states))
}
