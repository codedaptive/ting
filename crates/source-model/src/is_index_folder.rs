//! `is_index_folder`: a folder holding an index (Ting's or CodeGraph's), never walked. Public: sync's watcher
//! skips the same folders, through its `is_in_data_folder`.

use crate::is_plain_folder_name::is_plain_folder_name;

/// The fork's `isCodeGraphDataDir` with the index folder's name given by the caller, so a build for a CLI request's
/// folder skips that folder: `.ccting`, any `.ccting-*` sibling (another environment's index, such as WSL's
/// `.ccting-wsl`), `.codegraph` and any `.codegraph-*` sibling (CodeGraph's own index) whatever `folder` is, and
/// `folder` itself when it is a plain folder name.
pub fn is_index_folder(name: &str, folder: &str) -> bool {
    name == shared_model::DEFAULT_INDEX_FOLDER
        || name.starts_with(".ccting-")
        || name == ".codegraph"
        || name.starts_with(".codegraph-")
        || (is_plain_folder_name(folder) && name == folder)
}
