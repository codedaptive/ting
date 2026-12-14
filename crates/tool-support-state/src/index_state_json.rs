//! `index_state_json`: the index states an answer was read from, as JSON.

use ::graph_api::LayerState;
use serde_json::{json, Value};

use crate::layer_folder::layer_folder;

/// An array with one `{"folder", "revision", "writes"}` object per layer, top layer first, keys in that order
/// (SPEC-codegraph-server rule 53). `folder` is the folder the layer's index belongs to (`layer_folder`). `revision`
/// is the recorded revision, or null when none is recorded or it is empty.
pub fn index_state_json(states: &[LayerState]) -> Value {
    Value::Array(
        states
            .iter()
            .map(|state| {
                let folder = layer_folder(state.layer.path());
                let revision = state.recorded_revision.as_deref().filter(|r| !r.is_empty());
                json!({"folder": folder.to_string_lossy(), "revision": revision, "writes": state.writes})
            })
            .collect(),
    )
}
