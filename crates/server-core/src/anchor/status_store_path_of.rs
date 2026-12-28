use super::{current_generation::current_generation, own_layer_key_in};
use ::store::location::database_path_in;
use ::store::registry::{RegistryState, StoreState};
use std::path::{Path, PathBuf};

pub fn status_store_path_of(state: Option<&RegistryState>, root: &Path, folder: Option<&str>) -> PathBuf {
    state
        .and_then(|state| current_generation(state, &own_layer_key_in(root, folder)))
        .filter(|record| record.state == StoreState::Published)
        .map_or_else(|| database_path_in(root, folder), |record| record.file.clone())
}
