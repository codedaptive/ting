use super::LAYER_SYNTHESIS_UNHELD_INPUTS_KEY;
use ::store::{Store, StoreError};

pub(crate) fn unheld_inputs_unreadable(store: &Store, error: serde_json::Error) -> StoreError {
    StoreError::Unreadable {
        path: store.path().to_owned(),
        reason: format!("{LAYER_SYNTHESIS_UNHELD_INPUTS_KEY}: {error}"),
    }
}
