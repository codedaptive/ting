use super::server_data_folder;
use crate::projects::folder_key;
use ::store::location::index_dir_in;
use ::store::registry::OwnLayerKey;
use std::path::Path;

pub fn own_layer_key_in(root: &Path, folder: Option<&str>) -> OwnLayerKey {
    let folder = folder_key(root, folder).or_else(server_data_folder);
    let dir = index_dir_in(root, folder.as_deref());
    OwnLayerKey {
        folder: root.to_string_lossy().into_owned(),
        index_folder: dir.file_name().unwrap_or_default().to_string_lossy().into_owned(),
    }
}
