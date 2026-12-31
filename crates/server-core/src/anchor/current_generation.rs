use ::store::registry::{GenerationRecord, OwnLayerKey, RegistryState};

pub(super) fn current_generation<'a>(state: &'a RegistryState, key: &OwnLayerKey) -> Option<&'a GenerationRecord> {
    let layer = state.own_layers.iter().find(|layer| &layer.key == key)?;
    let current = layer.current_generation?;
    layer.generations.iter().find(|record| record.generation == current)
}
