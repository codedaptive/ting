use std::path::Path;

use super::open_layer_base_held::open_layer_base_held;
use super::read_layer_currency_in::read_layer_currency_in;
use crate::folder::{index_folder, LiveHandle};
use crate::registry::{drop_marker, project_layer_of};
use ::index::overlay::OverlayCurrency;
use ::store::location::database_path_in;
use ::store::{LayeredStore, StoreError};

pub fn layer_finished(state_dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    let path = database_path_in(root, index_folder(folder).as_deref());
    if !matches!(drop_marker(state_dir, root).try_exists(), Ok(false)) || !path.is_file() {
        return false;
    }
    if !matches!(
        read_layer_currency_in(state_dir, root, folder),
        Ok(Some(OverlayCurrency::Current | OverlayCurrency::Stale))
    ) {
        return false;
    }
    let Some(layer) = project_layer_of(state_dir, root) else {
        return false;
    };
    let Ok(base) = open_layer_base_held(state_dir, Path::new(&layer.base), folder) else {
        return false;
    };
    let _live = LiveHandle::open(&path, "a layer finish read");
    let Ok(reader) = LayeredStore::open_reader(&path, base.store) else {
        return false;
    };
    matches!(reader.write_count(), Ok(1..) | Err(StoreError::StaleLayer { .. }))
}
