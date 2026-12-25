use ::store::{LayerOrigin, LayerState};
use serde_json::{json, Value};

use super::layer_folder::layer_folder;

pub fn index_state_json(states: &[LayerState]) -> Value {
    Value::Array(states.iter().map(layer_entry).collect())
}

fn layer_entry(state: &LayerState) -> Value {
    let folder = layer_folder(state.layer.path()).to_string_lossy();
    let revision = state.recorded_revision.as_deref().filter(|r| !r.is_empty());
    let writes = state.writes;
    match &state.origin {
        None => json!({"folder": folder, "revision": revision, "writes": writes}),
        Some(LayerOrigin::Own { generation }) => {
            json!({"folder": folder, "revision": revision, "writes": writes, "generation": generation})
        }
        Some(LayerOrigin::Graph { branch, identity }) => {
            json!({"folder": branch, "revision": revision, "writes": writes, "graph": identity})
        }
    }
}
