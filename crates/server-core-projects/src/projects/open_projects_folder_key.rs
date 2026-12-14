//! `folder_key`: the data-folder part of an open-project row's key (spec rule 39).

use crate::same_data_folder::same_data_folder;
use project_roots::server_data_folder;
use ::store::location::index_dir_in;
use std::path::Path;

/// The data-folder name a request's `folder` (its raw `CCTING_DIR`; None when unset) gives at `root`, or None
/// when that is the server's own folder there (`same_data_folder` against `server_data_folder`, the process's
/// `CCTING_DIR`). The request's folder resolves through `index_dir_in`, never the server's own setting:
/// unset or blank is the store's default folder (`.ccting`, or `.ccting-wsl` for a fresh project on a Windows
/// drive under WSL), and an invalid name is `.ccting`. It keys None only when it names the same folder as the
/// server's, so a request and the server naming one folder share one row and one handle.
pub fn folder_key(root: &Path, folder: Option<&str>) -> Option<String> {
    if same_data_folder(root, folder, server_data_folder().as_deref()) {
        return None;
    }
    let resolved = index_dir_in(root, folder);
    resolved.file_name().map(|name| name.to_string_lossy().into_owned())
}
