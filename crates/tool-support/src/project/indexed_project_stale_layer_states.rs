//! `IndexedProject::stale_layer_states`: the behind layer and the stack's layer states when a layer is not caught up
//! over its base.
//! No sibling test: it needs a real overlay whose base has moved. The test `zit_stale_pin_answers_guidance`
//! (crates/ccting/tests/tools/tool_support_open_indexed_project_over.rs) proves it.

use ::store::{LayerId, LayerState, StateRead, StoreError};

use super::indexed_project::IndexedProject;

impl IndexedProject {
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
}
