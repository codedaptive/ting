use ::store::registry::{GraphRecord, RegistryState};
use ::store::StoreError;

pub(super) fn pinned_graphs<'a>(
    registry: &'a RegistryState,
    nearest: &'a [String],
) -> Result<Vec<(&'a str, &'a GraphRecord)>, StoreError> {
    nearest
        .iter()
        .map(|pin| {
            registry
                .graphs
                .iter()
                .find(|graph| graph.identity.as_ref() == Some(pin))
                .map(|graph| (pin.as_str(), graph))
                .ok_or_else(|| StoreError::NotInRegistry { what: format!("graph {pin}") })
        })
        .collect()
}
