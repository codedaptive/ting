use std::path::Path;

use super::current_generation::current_generation;
use super::own_layer_key::own_layer_key;
use super::service_shared::ServiceShared;
use crate::folder::index_folder;
use ::store::registry::StoreState;

pub(super) fn own_layer_built(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> bool {
    let key = own_layer_key(root, index_folder(folder).as_deref());
    shared.read_registry().is_ok_and(|(_, registry)| {
        current_generation(&registry, &key)
            .is_some_and(|generation| generation.state == StoreState::Published && generation.file.is_file())
    })
}
