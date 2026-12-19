use std::collections::BTreeSet;

use super::{unheld_inputs_unreadable, LAYER_SYNTHESIS_UNHELD_INPUTS_KEY};
use ::store::{Store, StoreError};

pub fn layer_synthesis_unheld_inputs(store: &Store) -> Result<BTreeSet<String>, StoreError> {
    let Some(value) = store.own_metadata(LAYER_SYNTHESIS_UNHELD_INPUTS_KEY)? else {
        return Ok(BTreeSet::new());
    };
    serde_json::from_str(&value).map_err(|error| unheld_inputs_unreadable(store, error))
}
