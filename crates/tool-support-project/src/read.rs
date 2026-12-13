//! Read the current index state and check its base layers.
use crate::IndexedProject;
use std::collections::HashMap;
use std::sync::{Arc, PoisonError};
use store::{LayerId, LayerState, StateRead, Store, StoreError};

impl IndexedProject {
    /// Run `read` on this project so every row it uses comes from one state of the index (SPEC-codegraph-server rule
    /// 54), through the graph's store's `read_one_state`; `read` may run up to `STATE_READ_TRIES` times. A try whose
    /// reads went through the graph and met a store error (its error slot, `take_error`) has that error as its
    /// outcome, so a store error on a try a write moved is tried again, and on a settled try it is returned.
    pub fn read_state<T>(
        &self,
        mut read: impl FnMut(&IndexedProject) -> Result<T, StoreError>,
    ) -> Result<StateRead<T>, StoreError> {
        self.graph().store().read_one_state(|_| {
            let outcome = read(self);
            match self.graph().take_error() {
                Some(error) => Err(error),
                None => outcome,
            }
        })
    }

    /// The layer that is behind and the states of every layer of an overlay's stack, top first, when the graph's
    /// store's change stamp (`Store::revision`, which checks each layer's pin) fails with `StoreError::StaleLayer`: a
    /// layer was built over a base revision that has since moved (SPEC-codegraph-server rule 11, No mixed revisions).
    /// The behind layer is the error's `layer`: in a stack a behind middle layer's error passes up unchanged through
    /// the top's pin check, so it names the middle layer, not the top. The states come from a read in one state that
    /// reads no rows (`Store::read_one_state`), whose stamps check no pin. `None` on a plain index, when the stamp
    /// answers, when it fails with any other error, or when the states cannot be read.
    pub fn stale_layer_states(&self) -> Option<(LayerId, Vec<LayerState>)> {
        self.base.as_ref()?;
        let store = self.graph().store();
        let Err(StoreError::StaleLayer { layer, .. }) = store.revision() else {
            return None;
        };
        match store.read_one_state(|_| Ok(())).ok()? {
            StateRead::Read { states, .. } | StateRead::Unsettled { states } => Some((layer, states)),
        }
    }

    /// The ids of the merged view's nodes in every path the layers hold over the bottom index: a path whose merged
    /// file record's content hash differs from the bottom index's, or that the bottom index lacks. A path a layer
    /// deletes needs none, since the merged reads already hide its rows below. Empty on a plain index. Cached on the
    /// merged store's revision, so it is read again only after the overlay moves.
    ///
    /// A store error comes back as its text: on a layer whose pin no longer matches the layer below, the
    /// `StoreError::StaleLayer` that asks to rebuild the overlay.
    pub(crate) fn layer_ids(&self) -> Result<Arc<Vec<String>>, String> {
        let Some(base) = self.base.as_ref() else {
            return Ok(Arc::default());
        };
        let merged = self.graph.store();
        let revision = merged.revision().map_err(|e| e.to_string())?;
        let mut slot = self.layer_ids.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((cached, ids)) = slot.as_ref() {
            if *cached == revision {
                return Ok(Arc::clone(ids));
            }
        }
        let ids = Arc::new(read_layer_ids(merged, base).map_err(|e| e.to_string())?);
        *slot = Some((revision, Arc::clone(&ids)));
        Ok(ids)
    }
}

/// The ids of `merged`'s nodes in the paths whose hash differs from `base`'s or that `base` lacks.
fn read_layer_ids(merged: &Store, base: &Store) -> Result<Vec<String>, StoreError> {
    let base_hashes: HashMap<String, String> = base.file_hashes()?.into_iter().collect();
    let mut ids = Vec::new();
    for (path, hash) in merged.file_hashes()? {
        if base_hashes.get(&path) == Some(&hash) {
            continue;
        }
        ids.extend(merged.nodes_by_file(&path)?.into_iter().map(|node| node.id));
    }
    Ok(ids)
}
