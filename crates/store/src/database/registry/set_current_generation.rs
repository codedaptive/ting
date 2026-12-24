use std::collections::BTreeMap;

use persistence_kit::TypedValue::{Int, Null};

use super::require_generation::require_generation;
use super::require_layer::require_layer;
use super::{OwnLayerKey, Registry};
use crate::StoreError;

impl Registry {
    pub fn set_current_generation(&self, key: &OwnLayerKey, generation: Option<u64>) -> Result<(), StoreError> {
        self.transaction(|rows| {
            let layer = require_layer(rows, key)?;
            let current = match generation {
                Some(n) => Int(require_generation(rows, key, n)?.0),
                None => Null,
            };
            let values = BTreeMap::from([("current_generation".into(), current)]);
            rows.update("registry_own_layers", values, &layer).map_err(StoreError::Kit)?;
            Ok(())
        })
    }
}
