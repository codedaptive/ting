use std::path::Path;

use crate::folder::index_folder as data_folder;
use ::store::location::index_dir_in;
use ::store::registry::OwnLayerKey;

pub(super) fn own_layer_key(root: &Path, index_folder: Option<&str>) -> OwnLayerKey {
    let index_dir = index_dir_in(root, data_folder(index_folder).as_deref());
    OwnLayerKey {
        folder: root.to_string_lossy().into_owned(),
        index_folder: index_dir.file_name().unwrap_or_default().to_string_lossy().into_owned(),
    }
}
