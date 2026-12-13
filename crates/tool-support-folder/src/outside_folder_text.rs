//! `outside_folder_text`: the answer for a path argument outside a partial folder.

/// The text for `path` when it lies outside a partial folder, in place of a "not found" answer that
/// would read as if the path did not exist in the repository.
pub fn outside_folder_text(path: &str) -> String {
    format!("\"{path}\" is outside this folder: the folder holds only part of the repository, and its index covers only the folder's paths.")
}
