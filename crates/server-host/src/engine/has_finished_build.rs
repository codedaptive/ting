use ::builder::open_layer_base;
use ::builder::registry::project_layer_of;
use ::store::location::{database_path, database_path_in};
use ::store::{LayeredStore, StoreError};
use std::path::{Path, PathBuf};

pub(super) fn has_finished_build(state: &Path, layer: &Path, folder: Option<&str>) -> bool {
    let path = match folder {
        None => database_path(layer),
        Some(_) => database_path_in(layer, folder),
    };
    if !path.is_file() {
        return false;
    }
    let Some(base) = project_layer_of(state, layer).map(|record| PathBuf::from(record.base)) else {
        return true;
    };
    let Ok(base) = open_layer_base(state, &base, folder) else {
        return true;
    };
    let first_build = LayeredStore::open_reader(&path, base).and_then(|reader| reader.write_count());
    !matches!(first_build, Ok(0) | Err(StoreError::SchemaVersion { found: 0, .. } | StoreError::NotAnOverlay { .. }))
}
