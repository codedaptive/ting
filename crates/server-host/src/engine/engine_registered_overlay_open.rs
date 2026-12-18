use super::has_finished_build::has_finished_build;
use super::Engine;
use crate::overlay::layer_bases;
use ::builder::registry::project_layer_of;
use ::server_core::protocol::building_note::building_note;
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
