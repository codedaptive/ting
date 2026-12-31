use std::sync::Arc;

use super::{open_stack_layer, StackLayer, StackLevels, StackOpen};
use crate::database::{LayeredStore, StoreError};
use crate::registry::Registry;

pub(in crate::database) fn open_stack_levels(
    registry: &Registry,
    layers: &[StackLayer],
    how: StackOpen,
) -> Result<StackLevels, StoreError> {
    let Some((bottom, above)) = layers.split_last() else {
        return Err(StoreError::NotInRegistry { what: "an empty stack".into() });
    };
    let mut levels = StackLevels {
        bottom: Arc::new(open_stack_layer(Some(registry), bottom, how, false)?),
        above: Vec::with_capacity(above.len()),
    };
    for layer in above.iter().rev() {
        let store = open_stack_layer(Some(registry), layer, how, true)?;
        let layered = LayeredStore::new(store, levels.top());
        levels.above.push(Arc::new(layered));
    }
    Ok(levels)
}
