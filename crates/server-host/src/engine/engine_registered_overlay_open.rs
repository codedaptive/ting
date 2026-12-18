use super::Engine;
use crate::overlay::layer_bases;
use ::builder::open_layer_base;
use ::builder::registry::project_layer_of;
use ::server_core::protocol::building_note::building_note;
use ::store::location::{database_path, database_path_in};
use ::store::{LayeredStore, StoreError};
use std::path::{Path, PathBuf};

impl Engine {
    pub(crate) fn registered_overlay_open(
        &self,
        root: &Path,
        anchor_root: &Path,
        folder: Option<&str>,
        needs_ensure: bool,
    ) -> Option<Option<String>> {
        let state = self.state_dir.as_deref()?;
        self.builder.as_ref()?;
        let mut bases = layer_bases(root, |at| project_layer_of(state, at));
        bases.pop()?;
        if needs_ensure {
            self.ensure_start(root, anchor_root, folder);
        }
        for layer in bases.iter().rev().map(PathBuf::as_path).chain([root]) {
            if !has_finished_build(state, layer, folder) {
                return Some(Some(building_note(layer)));
            }
        }
        Some(None)
    }
}

fn has_finished_build(state: &Path, layer: &Path, folder: Option<&str>) -> bool {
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
