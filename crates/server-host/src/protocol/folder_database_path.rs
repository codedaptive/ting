use std::path::{Path, PathBuf};

pub(super) fn folder_database_path(root: &Path, folder: Option<&str>, server_folder: Option<&str>) -> PathBuf {
    let named = folder.filter(|name| !name.trim().is_empty());
    ::store::location::database_path_in(root, named.or(server_folder))
}
