use super::{current_generation::current_generation, own_layer_key_in};
use ::store::registry::{RegistryState, StoreState};
use std::path::Path;

pub fn own_layer_published_in(state: &RegistryState, root: &Path, folder: Option<&str>) -> bool {
    current_generation(state, &own_layer_key_in(root, folder))
        .is_some_and(|record| record.state == StoreState::Published)
}
