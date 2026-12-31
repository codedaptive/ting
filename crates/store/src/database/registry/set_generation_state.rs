use std::collections::BTreeMap;

use persistence_kit::TypedValue::Text;

use super::require_generation::require_generation;
use super::require_layer::require_layer;
use super::{OwnLayerKey, Registry, StoreState};
use crate::StoreError;

impl Registry {
    pub fn set_generation_state(
        &self, key: &OwnLayerKey, generation: u64, state: StoreState,
    ) -> Result<(), StoreError> {
        self.transaction(|rows| {
            require_layer(rows, key)?;
            let (_, predicate) = require_generation(rows, key, generation)?;
            let values = BTreeMap::from([("state".into(), Text(state.as_str().into()))]);
            rows.update("registry_own_generations", values, &predicate).map_err(StoreError::Kit)?;
            Ok(())
        })
    }
}
