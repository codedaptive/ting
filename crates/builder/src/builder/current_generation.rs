use ::store::registry::{GenerationRecord, OwnLayerKey, RegistryState};

pub(super) fn current_generation<'a>(registry: &'a RegistryState, key: &OwnLayerKey) -> Option<&'a GenerationRecord> {
    let layer = registry.own_layers.iter().find(|layer| layer.key == *key)?;
    layer.generations.iter().find(|generation| Some(generation.generation) == layer.current_generation)
}
