use super::folder_database_path::folder_database_path;
use ::store::Store;
use std::path::Path;

pub(super) fn older_format_on_disk(root: &Path, folder: Option<&str>, server_folder: Option<&str>) -> bool {
    Store::needs_rebuild(&folder_database_path(root, folder, server_folder))
}
