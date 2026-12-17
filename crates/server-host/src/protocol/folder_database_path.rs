use std::path::{Path, PathBuf};

pub(super) fn folder_database_path(root: &Path, folder: Option<&str>) -> PathBuf {
    match folder {
        None => ::store::location::database_path(root),
        Some(name) => ::store::location::database_path_in(root, Some(name)),
    }
}
