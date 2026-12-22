use super::Engine;
use ::builder::registry::{project_layer_of, ProjectKind};
use ::builder::{layer_finished, open_layer_base};
use ::repo_state::LAYER_SCOPE_DIGEST_KEY;
use ::server_core::anchor::server_data_folder;
use ::store::location::database_path_in;
use ::store::LayeredStore;
use std::path::Path;

impl Engine {
    pub(crate) fn overlay_updating(&self, root: &Path, folder: Option<&str>) -> bool {
        let (Some(state), Some(_)) = (self.state_dir.as_deref(), &self.builder) else {
            return false;
        };
        let Some(layer) = project_layer_of(state, root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
            return false;
        };
        let path = database_path_in(root, folder.or(server_data_folder().as_deref()));
        if !path.is_file() || layer_finished(state, root, folder) {
            return false;
        }
        let digest = open_layer_base(state, Path::new(&layer.base), folder)
            .and_then(|base| LayeredStore::open_reader(&path, base))
            .and_then(|reader| reader.own_metadata(LAYER_SCOPE_DIGEST_KEY));
        matches!(digest, Ok(Some(value)) if !value.is_empty())
    }
}
