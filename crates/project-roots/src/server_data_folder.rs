//! `server_data_folder`: the data-folder name the server process's own `CCTING_DIR` names.

/// The data-folder name the server process's own `CCTING_DIR` names, read on every call; a value that is not
/// valid UTF-8 counts as unset, as the store's `index_dir` reads it.
pub fn server_data_folder() -> Option<String> {
    std::env::var("CCTING_DIR").ok()
}
