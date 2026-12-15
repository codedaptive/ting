//! `index_folder_from`: the index folder's name a `CCTING_DIR` value sets.

use crate::is_plain_folder_name::is_plain_folder_name;

/// The server spec's rule 39 index folder: `value` when it is a plain folder name, else `.ccting` (unset, or not a
/// plain name). A non-UTF-8 value is read lossily first.
pub fn index_folder_from(value: Option<&std::ffi::OsStr>) -> String {
    value
        .map(|folder| folder.to_string_lossy().into_owned())
        .filter(|folder| is_plain_folder_name(folder))
        .unwrap_or_else(|| shared_model::DEFAULT_INDEX_FOLDER.to_string())
}
